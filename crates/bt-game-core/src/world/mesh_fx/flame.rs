//! `world::mesh_fx::flame` (TU `id/flame.c`; wave 4d, unit `l6/water`): the flame of a torch or fire mesh. Its vertices are cut into
//! bands at large gaps in x and each band sways sideways with a wave of its own, while the texture scrolls upwards.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_idflame` | [`FlameEffect::band_of`] |
//! | `idflame_entrypoint_0` (kernel, over a run of vertices) | [`sway_flame`] |
//! | `idflame_entrypoint_1` (per vertex, the init's callback) | [`insert_sorted_x`] |
//! | `idflame_entrypoint_2` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idflame_entrypoint_3` | [`init_flame`], with its parts `find_band_starts` (H2) and `draw_band_waves` (H3) |
//! | `idflame_entrypoint_4` | [`update_flame`] |
//!
//! Original globals: `B_80800560_idflame` (the three words of the init's scratch vector: written at the init's start, freed and
//! cleared at its end, read by nothing else) is a local `Vec<i16>`; the heap block of the original is not ported (D-20).
//!
//! # Equivalence decisions
//!
//! - **The four band arrays are one table** ([`FlameEffect::bands`], O3, G-2), because the original's loops run one element past
//!   each array (`0..=band_count` with up to eight bands): the ninth element of an array is the first of the next one, and
//!   the ninth amplitude is the word behind the table, inside the 0xA0 bytes of the effect's data. The views
//!   ([`FlameEffect::phase`] and its siblings) address the table the way the original's arrays do.
//! - **At most eight bands** (`FLAME_BAND_LIMIT`): further gaps are ignored, as in the original.
//! - **The frequency's division by a draw from 0 to the mesh's height** divides by 0 for a flat mesh, where the original gets an
//!   infinity, as the console does for any division by 0 but 0 / 0.
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! - **G-2** (`func_80800000_idflame`, `idflame_entrypoint_3`, `idflame_entrypoint_4`, a bug reproduced): the loops over the bands
//!   run to `band_count` inclusive; with eight bands the ninth element of each band array is the first of the next one.
//!   The port reproduces it with the table and its views.
//! - A band count above 8 (never written by the init) would read behind the table: the port panics with
//!   [`BAND_COUNT_TOO_LARGE`].

use super::registry::LeafKernel;
use super::vp::truncate_to_i16;
use super::water::LeafEffectsWorld;
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::sin_radians;

/// The most bands a flame has (R-4.11: further gaps are ignored).
pub const FLAME_BAND_LIMIT: usize = 8;

/// The panic message for a band count above [`FLAME_BAND_LIMIT`].
pub const BAND_COUNT_TOO_LARGE: &str = "flame: the band count is above the limit of 8";

/// How many floats the table of the bands has: four arrays of eight and the word behind them (the ninth amplitude).
const BAND_WORDS: usize = 4 * FLAME_BAND_LIMIT + 1;

/// The flame's state (the 0x9C bytes of `IdFlame` in the 0xA0 of the effect's data).
#[derive(Clone, Debug, PartialEq)]
pub struct FlameEffect {
    /// The texture's scroll (+0), in texture units, wrapped above 8192.
    pub scroll: f32,
    /// The scroll's speed (+4): the effect's local id.
    pub speed: f32,
    /// The scroll as the kernel reads it (+8): the integer part, in 16 bits.
    pub texture_offset: i16,
    /// How many gaps cut the mesh into bands (+0xA): at most 8; there is one band more than gaps.
    pub band_count: u8,
    /// The x each band after the first starts at (+0xC).
    pub band_starts: [i16; FLAME_BAND_LIMIT],
    /// The bands' waves (+0x1C): the phases, the frequencies, the phase speeds and the amplitudes of eight each, and the word
    /// behind the last (G-2); see the views.
    pub bands: [f32; BAND_WORDS],
}

impl Default for FlameEffect {
    fn default() -> Self {
        Self {
            scroll: 0.0,
            speed: 0.0,
            texture_offset: 0,
            band_count: 0,
            band_starts: [0; FLAME_BAND_LIMIT],
            bands: [0.0; BAND_WORDS],
        }
    }
}

/// The index into the table of the bands of element `band` of the array that starts at `first`.
fn word(first: usize, band: usize) -> usize {
    assert!(band <= FLAME_BAND_LIMIT, "{BAND_COUNT_TOO_LARGE}");
    first + band
}

impl FlameEffect {
    /// The phase of a band (+0x1C): for `0..=8`, the element 8 is the first frequency (G-2).
    pub fn phase(&self, band: usize) -> f32 {
        self.bands[word(0, band)]
    }

    /// [`FlameEffect::phase`], writable.
    pub fn phase_mut(&mut self, band: usize) -> &mut f32 {
        &mut self.bands[word(0, band)]
    }

    /// The frequency of a band (+0x3C): the element 8 is the first phase speed.
    pub fn frequency(&self, band: usize) -> f32 {
        self.bands[word(FLAME_BAND_LIMIT, band)]
    }

    /// [`FlameEffect::frequency`], writable.
    pub fn frequency_mut(&mut self, band: usize) -> &mut f32 {
        &mut self.bands[word(FLAME_BAND_LIMIT, band)]
    }

    /// The phase speed of a band (+0x5C): the element 8 is the first amplitude.
    pub fn phase_speed(&self, band: usize) -> f32 {
        self.bands[word(2 * FLAME_BAND_LIMIT, band)]
    }

    /// [`FlameEffect::phase_speed`], writable.
    pub fn phase_speed_mut(&mut self, band: usize) -> &mut f32 {
        &mut self.bands[word(2 * FLAME_BAND_LIMIT, band)]
    }

    /// The amplitude of a band (+0x7C): the element 8 is the word behind the table.
    pub fn amplitude(&self, band: usize) -> f32 {
        self.bands[word(3 * FLAME_BAND_LIMIT, band)]
    }

    /// [`FlameEffect::amplitude`], writable.
    pub fn amplitude_mut(&mut self, band: usize) -> &mut f32 {
        &mut self.bands[word(3 * FLAME_BAND_LIMIT, band)]
    }

    /// F20. `func_80800000_idflame`: the band of an x: how many of the starts it has reached, counted from the first.
    ///
    /// # Panics
    ///
    /// For a band count above the limit ([`BAND_COUNT_TOO_LARGE`]).
    #[doc(alias = "func_80800000_idflame")]
    pub fn band_of(&self, x: i16) -> usize {
        let count = usize::from(self.band_count);
        assert!(count <= FLAME_BAND_LIMIT, "{BAND_COUNT_TOO_LARGE}");
        let mut band = 0;
        while band < count && x >= self.band_starts[band] {
            band += 1;
        }
        band
    }
}

/// F15. `idflame_entrypoint_0`: the kernel for a run of vertices: the texture's T moves by the scroll, and x moves sideways by the
/// amplitude of the vertex's band times the sine of its height (less the band's phase) in the band's frequency; each vertex in
/// that order, the band from the source's x and the height from the source's y.
///
/// # Panics
///
/// `src` and `dst` have the same length. At a float conversion where the console stops ([`truncate_to_i32`]), with the
/// vertices before it and its texture coordinate stored.
#[doc(alias = "idflame_entrypoint_0")]
pub fn sway_flame(flame: &FlameEffect, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "flame: a run of two lengths");
    let scroll = i32::from(flame.texture_offset);
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        output.texture[1] = (i32::from(input.texture[1]) + scroll) as i16;
        let band = flame.band_of(input.position[0]);
        output.position[0] = truncate_to_i16(
            f32::from(input.position[0])
                + flame.amplitude(band)
                    * sin_radians(
                        (flame.phase(band) - f32::from(input.position[1])) * flame.frequency(band),
                    ),
        );
    }
}

/// F16. `idflame_entrypoint_1`: the init's callback for one vertex: inserts the vertex's x into the sorted vector after the
/// elements that equal it (not a sort afterwards: the callback shape is the original's).
#[doc(alias = "idflame_entrypoint_1")]
pub fn insert_sorted_x(sorted: &mut Vec<i16>, vertex: &N64Vertex) {
    let value = vertex.position[0];
    let at = sorted
        .iter()
        .position(|&element| value < element)
        .unwrap_or(sorted.len());
    sorted.insert(at, value);
}

/// H2. The first part of the flame's init: the band starts. Every x of the sorted vector (from the second) that lies more than
/// `gap_limit` after the one before it starts a band, up to the limit of 8.
fn find_band_starts(flame: &mut FlameEffect, sorted: &[i16], gap_limit: f32) {
    flame.band_count = 0;
    for pair in sorted.windows(2) {
        let gap = (i32::from(pair[1]) - i32::from(pair[0])) as f32;
        if gap <= gap_limit {
            continue;
        }
        if usize::from(flame.band_count) < FLAME_BAND_LIMIT {
            flame.band_starts[usize::from(flame.band_count)] = pair[1];
            flame.band_count += 1;
        }
    }
}

/// H3. The second part of the flame's init: the wave of each band (and of the element behind the last, G-2): the phase 0, the
/// frequency a turn over a draw between half the mesh's height and its height, the phase speed a draw around the scroll's rate and
/// the amplitude a draw between two and five times the width's share; three draws per band, in that order.
fn draw_band_waves<W: LeafEffectsWorld>(
    world: &mut W,
    flame: &mut FlameEffect,
    height: f32,
    width_share: f32,
    local_id: i32,
) {
    let rate = local_id as f32 * height * 0.03125;
    for band in 0..=usize::from(flame.band_count) {
        *flame.phase_mut(band) = 0.0;
        *flame.frequency_mut(band) =
            std::f32::consts::TAU / world.secondary_float_in(height * 0.5, height);
        *flame.phase_speed_mut(band) = world.secondary_float_in(rate * 0.5, rate);
        *flame.amplitude_mut(band) = world.secondary_float_in(width_share * 2.0, width_share * 5.0);
    }
}

/// F17. `idflame_entrypoint_3`: starts the flame from the mesh group: its vertices' x values are gathered in order, the gaps larger
/// than 11% of the width start bands, and each band gets its waves. The scroll starts at 0 with the effect's local id as its speed.
///
/// # Panics
///
/// For a band count above the limit: never reached from the init, which stops at 8.
#[doc(alias = "idflame_entrypoint_3")]
pub fn init_flame<W: LeafEffectsWorld>(
    world: &mut W,
    flame: &mut FlameEffect,
    local_id: i32,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let vertex_count = world.mesh_group_vertex_count(groups, mesh);
    flame.scroll = 0.0;
    flame.speed = local_id as f32;
    let (low, high) = world.mesh_group_bounds(groups, mesh);
    let mut sorted: Vec<i16> = Vec::with_capacity(usize::try_from(vertex_count).unwrap_or(0));
    world.run_leaf_kernel(
        groups,
        mesh,
        LeafKernel::FlameCollect {
            flame,
            sorted: &mut sorted,
        },
    );
    let width = (i32::from(high.x) - i32::from(low.x)) as f32;
    find_band_starts(flame, &sorted, width * 0.11);
    let height = (i32::from(high.y) - i32::from(low.y)) as f32;
    draw_band_waves(world, flame, height, width * 0.0125, local_id);
}

/// F18. `idflame_entrypoint_4`: the frame's update: the scroll advances (and wraps above 8192), the phases of the bands move on and
/// the kernel runs over the mesh group.
///
/// # Panics
///
/// At a float conversion of the scroll where the console stops ([`truncate_to_i32`]), with the scroll already stored; and for a
/// band count above the limit ([`BAND_COUNT_TOO_LARGE`]).
#[doc(alias = "idflame_entrypoint_4")]
pub fn update_flame<W: LeafEffectsWorld>(
    world: &mut W,
    flame: &mut FlameEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let delta = world.frame_time();
    flame.scroll += flame.speed * 64.0 * delta;
    let mut scroll = truncate_to_i32(flame.scroll);
    if scroll > 8192 {
        flame.scroll -= 8192.0;
        scroll = truncate_to_i32(flame.scroll);
    }
    flame.texture_offset = scroll as i16;
    for band in 0..=usize::from(flame.band_count) {
        *flame.phase_mut(band) += flame.phase_speed(band) * delta;
    }
    world.run_leaf_kernel(groups, mesh, LeafKernel::FlameSway(flame));
}

#[cfg(test)]
mod tests {
    use super::super::water::test_support::{TestWorld, install_test_sine_table};
    use super::*;
    use bt_core::math::vec3::ShortVec3;

    fn vertex(x: i16, y: i16, texture_t: i16) -> N64Vertex {
        let mut vertex = N64Vertex::from_bytes(&[0; 16]);
        vertex.position = [x, y, 0];
        vertex.texture = [0, texture_t];
        vertex
    }

    fn banded(count: u8, starts: &[i16]) -> FlameEffect {
        let mut flame = FlameEffect {
            band_count: count,
            ..FlameEffect::default()
        };
        flame.band_starts[..starts.len()].copy_from_slice(starts);
        flame
    }

    #[test]
    fn the_views_of_band_8_alias_the_next_array_g_2() {
        install_test_sine_table();
        let mut flame = FlameEffect::default();
        for band in 0..=FLAME_BAND_LIMIT {
            *flame.phase_mut(band) = 1.0 + band as f32;
            *flame.frequency_mut(band) = 11.0 + band as f32;
            *flame.phase_speed_mut(band) = 21.0 + band as f32;
            *flame.amplitude_mut(band) = 31.0 + band as f32;
        }
        // The ninth element of an array is the first of the next one; the ninth amplitude is the word behind.
        assert_eq!(flame.phase(8), flame.frequency(0));
        assert_eq!(flame.frequency(8), flame.phase_speed(0));
        assert_eq!(flame.phase_speed(8), flame.amplitude(0));
        assert_eq!(flame.amplitude(8), flame.bands[32]);
        assert_eq!(flame.frequency(0), 9.0);
        assert_eq!(flame.phase_speed(0), 19.0);
        assert_eq!(flame.amplitude(0), 29.0);
        assert_eq!(flame.amplitude(8), 39.0);
        // The others are their own.
        assert_eq!((flame.phase(7), flame.frequency(7)), (8.0, 18.0));
        assert_eq!((flame.phase_speed(7), flame.amplitude(7)), (28.0, 38.0));
        assert_eq!(flame.bands[0], 1.0);
    }

    #[test]
    #[should_panic(expected = "the band count is above the limit")]
    fn a_band_above_8_is_refused() {
        install_test_sine_table();
        let _ = FlameEffect::default().phase(9);
    }

    #[test]
    fn the_band_of_an_x_counts_the_starts_it_has_reached() {
        install_test_sine_table();
        let flame = banded(3, &[10, 20, 30]);
        for (x, band) in [
            (-100, 0),
            (9, 0),
            (10, 1),
            (19, 1),
            (20, 2),
            (29, 2),
            (30, 3),
            (32767, 3),
        ] {
            assert_eq!(flame.band_of(x), band, "{x}");
        }
        // Only band_count starts count.
        let two = banded(2, &[10, 20, 30]);
        assert_eq!(two.band_of(100), 2);
        assert_eq!(banded(0, &[10]).band_of(100), 0);
        // An unsorted table stops at the first start not reached.
        assert_eq!(banded(3, &[10, 50, 20]).band_of(25), 1);
        let eight = banded(8, &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(eight.band_of(8), 8);
    }

    #[test]
    #[should_panic(expected = "the band count is above the limit")]
    fn a_band_count_above_8_is_refused() {
        install_test_sine_table();
        let _ = banded(9, &[]).band_of(0);
    }

    #[test]
    fn the_kernel_scrolls_the_texture_and_sways_x_by_the_band() {
        install_test_sine_table();
        let mut flame = banded(1, &[50]);
        flame.texture_offset = 300;
        // Band 0: phase pi/4 over y = 0, frequency 1, amplitude 10: sin = 0.7071.
        *flame.phase_mut(0) = std::f32::consts::FRAC_PI_4;
        *flame.frequency_mut(0) = 1.0;
        *flame.amplitude_mut(0) = 10.0;
        // Band 1: phase 0 over y = 0 is sin 0 = 0, amplitude 99.
        *flame.frequency_mut(1) = 1.0;
        *flame.amplitude_mut(1) = 99.0;
        let src = [vertex(20, 0, 32500), vertex(80, 0, -5)];
        let mut dst = [vertex(1, 2, 3), vertex(1, 2, 3)];
        sway_flame(&flame, &src, &mut dst);
        assert_eq!(dst[0].position, [27, 2, 0]);
        assert_eq!(dst[0].texture, [0, -32736]);
        assert_eq!(dst[1].position, [80, 2, 0]);
        assert_eq!(dst[1].texture[1], 295);
    }

    #[test]
    fn the_height_is_subtracted_from_the_phase_and_multiplied_by_the_frequency() {
        install_test_sine_table();
        let mut flame = FlameEffect::default();
        *flame.phase_mut(0) = 3.0;
        *flame.frequency_mut(0) = 0.5;
        *flame.amplitude_mut(0) = 100.0;
        // (3 - 1) * 0.5 = 1 rad: sin = 0.8415.
        let src = [vertex(0, 1, 0)];
        let mut dst = [vertex(0, 0, 0)];
        sway_flame(&flame, &src, &mut dst);
        assert_eq!(dst[0].position[0], 84);
        // The band is looked up with the source's x; the destination's own x does not matter.
        let one = banded(1, &[10]);
        let mut flame = FlameEffect {
            band_count: 1,
            band_starts: one.band_starts,
            ..flame
        };
        *flame.amplitude_mut(1) = 0.0;
        let mut dst = [vertex(500, 0, 0)];
        sway_flame(&flame, &[vertex(10, 1, 0)], &mut dst);
        assert_eq!(dst[0].position[0], 10);
    }

    #[test]
    fn the_sorted_insert_keeps_the_values_in_order() {
        install_test_sine_table();
        let mut sorted = Vec::new();
        for x in [5, -3, 9, 5, 0, 9, -3] {
            insert_sorted_x(&mut sorted, &vertex(x, 0, 0));
        }
        assert_eq!(sorted, vec![-3, -3, 0, 5, 5, 9, 9]);
    }

    fn flame_world(width: i16, height: i16, gathered: &[i16]) -> TestWorld {
        TestWorld {
            bounds: (
                ShortVec3::new(-10, 3, 0),
                ShortVec3::new(-10 + width, 3 + height, 5),
            ),
            vertex_count: gathered.len() as i16,
            gathered: gathered.to_vec(),
            ..TestWorld::default()
        }
    }

    #[test]
    fn a_gap_wider_than_11_percent_of_the_width_starts_a_band() {
        install_test_sine_table();
        let mut world = flame_world(100, 64, &[0, 5, 40, 41, 52, 100, 100]);
        let mut flame = banded(5, &[1, 2, 3, 4, 5, 6, 7, 8]);
        flame.scroll = 7.0;
        init_flame(&mut world, &mut flame, 3, MeshGroupsRef(1), 2);
        // Gaps: 5, 35 (start 40), 1, 11 (not more than 11), 48 (start 100), 0.
        assert_eq!(flame.band_count, 2);
        assert_eq!(flame.band_starts[..2], [40, 100]);
        assert_eq!((flame.scroll, flame.speed), (0.0, 3.0));
        assert_eq!(world.kernels, vec!["collect"]);
        assert_eq!(world.targets, vec![(1, 2)]);
    }

    #[test]
    fn a_gap_equal_to_the_limit_is_no_gap() {
        install_test_sine_table();
        let mut world = flame_world(100, 64, &[0, 11]);
        let mut flame = FlameEffect::default();
        init_flame(&mut world, &mut flame, 1, MeshGroupsRef(1), 2);
        assert_eq!(flame.band_count, 0);
        let mut world = flame_world(100, 64, &[0, 12]);
        init_flame(&mut world, &mut flame, 1, MeshGroupsRef(1), 2);
        assert_eq!((flame.band_count, flame.band_starts[0]), (1, 12));
        // A gap across the whole 16 bits does not wrap.
        let mut world = flame_world(100, 64, &[-30000, 30000]);
        init_flame(&mut world, &mut flame, 1, MeshGroupsRef(1), 2);
        assert_eq!((flame.band_count, flame.band_starts[0]), (1, 30000));
    }

    #[test]
    fn a_flame_without_vertices_has_one_band() {
        install_test_sine_table();
        let mut world = flame_world(100, 64, &[]);
        let mut flame = banded(3, &[1, 2, 3]);
        init_flame(&mut world, &mut flame, 1, MeshGroupsRef(1), 2);
        assert_eq!(flame.band_count, 0);
        assert_eq!(world.asked.len(), 3);
    }

    #[test]
    fn at_most_8_bands_start_and_the_ninth_set_of_draws_lands_in_the_next_array_g_2() {
        install_test_sine_table();
        let xs: Vec<i16> = (0..12).map(|i| i * 50).collect();
        let mut world = flame_world(100, 64, &xs);
        // 27 draws: each is its index plus 1 (so that the frequency's division is by something).
        world.draws = (1..=27).map(|i| i as f32).collect();
        let mut flame = FlameEffect::default();
        init_flame(&mut world, &mut flame, 2, MeshGroupsRef(1), 2);
        assert_eq!(flame.band_count, 8);
        assert_eq!(flame.band_starts, [50, 100, 150, 200, 250, 300, 350, 400]);
        assert_eq!(world.asked.len(), 27);
        // Band 0: draw 1 (frequency), 2 (phase speed), 3 (amplitude); band 8: draws 25, 26, 27.
        assert_eq!(flame.phase_speed(1), 5.0);
        assert_eq!(flame.amplitude(1), 6.0);
        assert_eq!(flame.frequency(1), std::f32::consts::TAU / 4.0);
        // The ninth band overwrites the first band's frequency (with its phase 0), phase speed and amplitude.
        assert_eq!(flame.frequency(0), 0.0);
        assert_eq!(flame.phase_speed(0), std::f32::consts::TAU / 25.0);
        assert_eq!(flame.amplitude(0), 26.0);
        assert_eq!(flame.bands[32], 27.0);
    }

    #[test]
    fn the_draws_are_three_per_band_with_these_ranges() {
        install_test_sine_table();
        // Width 100 (share 1.25), height 64, local id 2: the rate is 2 * 64 / 32 = 4.
        let mut world = flame_world(100, 64, &[0, 50]);
        world.draws = vec![16.0, 1.0, 3.0, 8.0, 2.0, 4.0];
        let mut flame = FlameEffect::default();
        init_flame(&mut world, &mut flame, 2, MeshGroupsRef(1), 2);
        let ranges = [(32.0, 64.0), (2.0, 4.0), (2.5, 6.25)];
        assert_eq!(world.asked, [ranges, ranges].concat());
        assert_eq!(flame.band_count, 1);
        assert_eq!(flame.frequency(0), std::f32::consts::TAU / 16.0);
        assert_eq!((flame.phase_speed(0), flame.amplitude(0)), (1.0, 3.0));
        assert_eq!(flame.frequency(1), std::f32::consts::TAU / 8.0);
        assert_eq!((flame.phase_speed(1), flame.amplitude(1)), (2.0, 4.0));
        assert_eq!((flame.phase(0), flame.phase(1)), (0.0, 0.0));
    }

    #[test]
    fn a_flat_flame_gets_an_infinite_frequency() {
        install_test_sine_table();
        let mut world = flame_world(100, 0, &[]);
        let mut flame = FlameEffect::default();
        init_flame(&mut world, &mut flame, 2, MeshGroupsRef(1), 2);
        assert_eq!(flame.frequency(0), f32::INFINITY);
    }

    #[test]
    fn the_update_scrolls_and_wraps_above_8192() {
        install_test_sine_table();
        let mut world = TestWorld {
            frame: 0.5,
            ..TestWorld::default()
        };
        let mut flame = FlameEffect {
            speed: 2.0,
            ..banded(1, &[5])
        };
        *flame.phase_speed_mut(0) = 4.0;
        *flame.phase_speed_mut(1) = 8.0;
        *flame.phase_mut(1) = 1.0;
        update_flame(&mut world, &mut flame, MeshGroupsRef(3), 4);
        assert_eq!((flame.scroll, flame.texture_offset), (64.0, 64));
        assert_eq!((flame.phase(0), flame.phase(1)), (2.0, 5.0));
        assert_eq!(
            (world.kernels.clone(), world.targets.clone()),
            (vec!["flame"], vec![(3, 4)])
        );
        // The bands past the count do not move.
        assert_eq!(flame.phase_speed(2), 0.0);
        flame.scroll = 8128.0;
        update_flame(&mut world, &mut flame, MeshGroupsRef(3), 4);
        // 8192 is not above 8192.
        assert_eq!((flame.scroll, flame.texture_offset), (8192.0, 8192));
        update_flame(&mut world, &mut flame, MeshGroupsRef(3), 4);
        assert_eq!((flame.scroll, flame.texture_offset), (64.0, 64));
        flame.scroll = 8100.5;
        update_flame(&mut world, &mut flame, MeshGroupsRef(3), 4);
        assert_eq!((flame.scroll, flame.texture_offset), (8164.5, 8164));
    }

    #[test]
    fn the_update_moves_the_ninth_band_too_with_8_bands_g_2() {
        install_test_sine_table();
        let mut world = TestWorld {
            frame: 1.0,
            ..TestWorld::default()
        };
        let mut flame = banded(8, &[1, 2, 3, 4, 5, 6, 7, 8]);
        for band in 0..=8 {
            *flame.phase_speed_mut(band) = 1.0;
        }
        update_flame(&mut world, &mut flame, MeshGroupsRef(0), 0);
        // Band 8's phase is the first frequency (0 + 1); the phase speeds are overwritten in order.
        assert_eq!(flame.frequency(0), 1.0);
        assert_eq!(flame.phase(7), 1.0);
    }
}
