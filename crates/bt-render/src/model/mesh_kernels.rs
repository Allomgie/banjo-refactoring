//! The per-vertex kernels of the map mesh animator: what happens to the
//! vertices of one mesh group in a frame of a vertex effect (a fade, a
//! translation, an offset, a colour lerp or scale, an alpha, a rotation about
//! the group's centre).
//!
//! Ported from `core2/1EC6180.c`, the 9 per-vertex callbacks the mapping gives
//! to `bt_render::model`; the controller of that TU (the effect's state,
//! timer, sound and callbacks) belongs to `bt_game::world::mesh_fx`. The
//! kernels are the callbacks of the glid overlay's for-each-vertex of a mesh
//! (`_glid_entrypoint_0`): each gets the source vertices, the destination
//! vertices, the number of them and the effect's state, and writes some fields
//! of each destination vertex from the source vertex and the state.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800EC9F0` | [`fade_vertex_colors`] |
//! | `func_800ECD60` | [`translate_vertices`] with [`Easing::Quartic`] |
//! | `func_800ECEEC` | [`translate_vertices`] with [`Easing::Linear`] |
//! | `func_800ED064` | [`offset_vertices`] with [`Axis::Y`] |
//! | `func_800ED0D4` | [`offset_vertices`] with [`Axis::Z`] |
//! | `func_800ED144` | [`lerp_vertex_colors`] |
//! | `func_800ED424` | [`scale_vertex_colors`] |
//! | `func_800ED79C` | [`lerp_vertex_alpha`] |
//! | `func_800ED7F8` | [`rotate_vertices_about_center`] |
//! | `chdiggerbossdoor_entrypoint_1` | [`raise_vertices`] |
//!
//! # The state
//!
//! The original passes the effect's state block (about 0xA0 bytes) and the
//! kernels read different floats of it through different struct views
//! (`ColorState`, `StateECEEC`, `ColorED144`, a bare `f32 *`, `StateED7F8`).
//! The port gives each kernel the part it reads: [`ColorBlend`] (two colours
//! and a time), [`Translation`], [`Offset`], [`Rotation`]. The adapter of the
//! oracle builds them from the state block at the offsets the original reads.
//!
//! # Equivalence decisions
//!
//! - **Vertices are [`N64Vertex`]es** (16 bytes: the position, a flags word,
//!   the texture coordinates and the colour/normal bytes). A kernel writes
//!   only the fields it computes; the others of the destination vertex are
//!   left alone (the destination is not necessarily the source).
//! - **The count is the length of the slices.** The original loops from the
//!   source to the source plus the count; `func_800ED144` and
//!   `func_800ED79C` never read the source (the loop only counts), so their
//!   Rust functions take the destination only.
//! - **Float to byte.** A colour channel is a float stored into a `u8`: IDO
//!   converts through the `unsigned` sequence, so a negative result stores
//!   255 and a value beyond the `i32` range stops the game
//!   ([`truncate_to_u32`], R-4.5b); the port's functions panic there. A
//!   position is a float stored into an `s16`: it is truncated to `i32`
//!   ([`truncate_to_i32`]) and keeps its low 16 bits.
//! - **The offset kernels** add the offset (a float expression stored into an
//!   `s16`, so truncated first) to the `s16` position with wrapping.
//! - **The rotation** (`func_800ED7F8`). The decompilation calls it a 2D
//!   scale about the centre of the group's bounding box and the field it
//!   interpolates `scale`; the code passes the interpolated value as the
//!   *angle* of `func_800EF9A8`, the rotation about the Z axis (category D of
//!   the report): the vertices turn about the centre of the box, in degrees.
//!   The sine and cosine come from the game's table (D-18).
//! - **`func_800EFE50`**, the vector lerp of the translation kernels, is
//!   [`bt_core::math::geometry::lerp`]; the state's two vectors and the fraction
//!   are as in the C.
//! - **The unused argument.** Every kernel's first argument (`param_0`) is
//!   unused; it is not ported.
//!
//! No caller in the decompiled code: the kernels are called through the glid
//! overlay's for-each-vertex of the mesh, which is not decompiled.

use bt_assets::model::N64Vertex;
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::geometry;
use bt_core::math::vec3::{self, Vec3};

/// A blend between two colours: the four channels (red, green, blue, alpha) at
/// the start and at the end, and the time that has passed of the duration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorBlend {
    /// The channels at time 0.
    pub from: [f32; 4],
    /// The channels at the end of the duration.
    pub to: [f32; 4],
    /// The time that has passed.
    pub time: f32,
    /// The duration.
    pub duration: f32,
}

/// The easing of a translation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    /// The fraction of the time to the fourth power (`func_800ECD60`).
    Quartic,
    /// The fraction of the time (`func_800ECEEC`).
    Linear,
}

/// The translation of a mesh group: from one offset to another over a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Translation {
    /// The offset at time 0.
    pub start: Vec3,
    /// The offset at the end of the duration.
    pub end: Vec3,
    /// The time that has passed.
    pub time: f32,
    /// The duration.
    pub duration: f32,
}

/// The axis of an offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// The second position component (`func_800ED064`).
    Y,
    /// The third position component (`func_800ED0D4`).
    Z,
}

/// An offset of one axis: from a value to another over a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Offset {
    /// The offset at time 0.
    pub from: f32,
    /// The offset at the end of the duration.
    pub to: f32,
    /// The time that has passed.
    pub time: f32,
    /// The duration.
    pub duration: f32,
}

/// A rotation of a mesh group about the centre of its bounds: the angle in
/// degrees from one value to another over a time, and the two corners of the
/// bounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotation {
    /// The angle at time 0.
    pub from: f32,
    /// The angle at the end of the duration.
    pub to: f32,
    /// The lower corner of the group's bounds (x, y, z).
    pub min: [i16; 3],
    /// The upper corner of the group's bounds (x, y, z).
    pub max: [i16; 3],
    /// The time that has passed.
    pub time: f32,
    /// The duration.
    pub duration: f32,
}

/// The source vertices with the destination vertices at the same places.
///
/// # Panics
///
/// If `dst` is shorter than `src`.
fn pairs<'a>(
    src: &'a [N64Vertex],
    dst: &'a mut [N64Vertex],
) -> impl Iterator<Item = (&'a N64Vertex, &'a mut N64Vertex)> {
    assert!(
        dst.len() >= src.len(),
        "the destination has {} vertices, the source {}",
        dst.len(),
        src.len()
    );
    src.iter().zip(dst)
}

/// A colour channel from a float: through the `unsigned` conversion, keeping
/// the low eight bits.
fn channel(value: f32) -> u8 {
    truncate_to_u32(value) as u8
}

/// A position from a float: truncated to `i32`, keeping the low 16 bits.
fn position(value: f32) -> i16 {
    truncate_to_i32(value) as i16
}

/// Writes `(from + (to - from) * t) * source` into each colour channel of
/// the destination vertices, with `t` the time over the duration: a fade of
/// the existing vertex colours.
///
/// # Panics
///
/// If `dst` is shorter than `src`, or where a conversion stops the game.
#[doc(alias = "func_800EC9F0")]
pub fn fade_vertex_colors(blend: &ColorBlend, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    let t = blend.time / blend.duration;
    let step = blend_step(blend, t);
    for (src, dst) in pairs(src, dst) {
        for (c, out) in dst.color.iter_mut().enumerate() {
            *out = channel((blend.from[c] + step[c]) * f32::from(src.color[c]));
        }
    }
}

/// `(to - from) * t` per channel.
fn blend_step(blend: &ColorBlend, t: f32) -> [f32; 4] {
    std::array::from_fn(|c| (blend.to[c] - blend.from[c]) * t)
}

/// Writes `source + offset` into the positions of the destination vertices,
/// with the offset interpolated from the start to the end by the (eased)
/// fraction of the time.
///
/// # Panics
///
/// If `dst` is shorter than `src`, or where a conversion stops the game.
#[doc(alias = "func_800ECD60")]
#[doc(alias = "func_800ECEEC")]
pub fn translate_vertices(
    state: &Translation,
    easing: Easing,
    src: &[N64Vertex],
    dst: &mut [N64Vertex],
) {
    let mut t = state.time / state.duration;
    if easing == Easing::Quartic {
        t = t * t * t * t;
    }
    let mut offset = Vec3::ZERO;
    geometry::lerp(&mut offset, &state.start, &state.end, t);
    for (src, dst) in pairs(src, dst) {
        dst.position[0] = position(f32::from(src.position[0]) + offset.x);
        dst.position[1] = position(f32::from(src.position[1]) + offset.y);
        dst.position[2] = position(f32::from(src.position[2]) + offset.z);
    }
}

/// Writes `source + offset` into one position component of the destination
/// vertices, with the offset interpolated from the start to the end by the
/// fraction of the time and truncated to an `s16`.
///
/// # Panics
///
/// If `dst` is shorter than `src`, or where a conversion stops the game.
#[doc(alias = "func_800ED064")]
#[doc(alias = "func_800ED0D4")]
pub fn offset_vertices(state: &Offset, axis: Axis, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    let offset = position((state.time / state.duration) * (state.to - state.from) + state.from);
    let component = match axis {
        Axis::Y => 1,
        Axis::Z => 2,
    };
    for (src, dst) in pairs(src, dst) {
        dst.position[component] = src.position[component].wrapping_add(offset);
    }
}

/// Writes `source + height` into the second position component of the
/// destination vertices, with wrapping: the lift out of the arena of Hag 1
/// (`overlays/ch/digger/bossdoor.c`), whose callback reads the height from its
/// actor and truncates it to an `s16`.
///
/// # Panics
///
/// If `dst` is shorter than `src`.
#[doc(alias = "chdiggerbossdoor_entrypoint_1")]
pub fn raise_vertices(height: i16, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    for (src, dst) in pairs(src, dst) {
        dst.position[1] = src.position[1].wrapping_add(height);
    }
}

/// Writes the colour interpolated from the start to the end by the fraction
/// of the time into the destination vertices (the source is not read).
///
/// # Panics
///
/// Where a conversion stops the game.
#[doc(alias = "func_800ED144")]
pub fn lerp_vertex_colors(blend: &ColorBlend, dst: &mut [N64Vertex]) {
    let t = blend.time / blend.duration;
    let step = blend_step(blend, t);
    for dst in dst {
        for (c, out) in dst.color.iter_mut().enumerate() {
            *out = channel(blend.from[c] + step[c]);
        }
    }
}

/// Writes the source colours times the interpolated colour over 255 into the
/// destination vertices.
///
/// # Panics
///
/// If `dst` is shorter than `src`, or where a conversion stops the game.
#[doc(alias = "func_800ED424")]
pub fn scale_vertex_colors(blend: &ColorBlend, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    let t = blend.time / blend.duration;
    let step = blend_step(blend, t);
    let scale: [f32; 4] = std::array::from_fn(|c| (blend.from[c] + step[c]) / 255.0);
    for (src, dst) in pairs(src, dst) {
        for (c, out) in dst.color.iter_mut().enumerate() {
            *out = channel(f32::from(src.color[c]) * scale[c]);
        }
    }
}

/// Writes the alpha interpolated from the start to the end by the fraction of
/// the time (the fourth channel of the blend, truncated to an `int` and
/// stored in the low byte) into the destination vertices (the source is not
/// read).
///
/// # Panics
///
/// Where the conversion stops the game.
#[doc(alias = "func_800ED79C")]
pub fn lerp_vertex_alpha(blend: &ColorBlend, dst: &mut [N64Vertex]) {
    let t = blend.time / blend.duration;
    let alpha = truncate_to_i32(blend.from[3] + (blend.to[3] - blend.from[3]) * t);
    for dst in dst {
        dst.color[3] = alpha as u8;
    }
}

/// Rotates the destination vertices about the centre of the group's bounds in
/// the XY plane (the Z component of the position is not written): the
/// angle is interpolated from the start to the end by the fraction of the
/// time, in degrees.
///
/// # Panics
///
/// If `dst` is shorter than `src`, where a conversion stops the game, or as
/// [`vec3::rotate_z`] does.
#[doc(alias = "func_800ED7F8")]
pub fn rotate_vertices_about_center(state: &Rotation, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    let angle = state.from + (state.time / state.duration) * (state.to - state.from);
    let center = [
        (i32::from(state.min[0]) + i32::from(state.max[0])) as f32 * 0.5,
        (i32::from(state.min[1]) + i32::from(state.max[1])) as f32 * 0.5,
    ];
    for (src, dst) in pairs(src, dst) {
        let relative = Vec3::new(
            f32::from(src.position[0]) - center[0],
            f32::from(src.position[1]) - center[1],
            0.0,
        );
        let mut rotated = Vec3::ZERO;
        vec3::rotate_z(&mut rotated, &relative, angle);
        dst.position[0] = position(center[0] + rotated.x);
        dst.position[1] = position(center[1] + rotated.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertex(position: [i16; 3], color: [u8; 4]) -> N64Vertex {
        N64Vertex {
            position,
            flags: 0,
            texture: [0, 0],
            color,
        }
    }

    fn blend(from: f32, to: f32, time: f32) -> ColorBlend {
        ColorBlend {
            from: [from; 4],
            to: [to; 4],
            time,
            duration: 2.0,
        }
    }

    #[test]
    fn a_fade_multiplies_the_source_colours() {
        let src = [vertex([0; 3], [100, 200, 50, 255])];
        let mut dst = [vertex([5, 6, 7], [0; 4])];
        fade_vertex_colors(&blend(1.0, 0.0, 1.0), &src, &mut dst);
        assert_eq!(dst[0].color, [50, 100, 25, 127]);
        assert_eq!(dst[0].position, [5, 6, 7]);
    }

    #[test]
    fn a_negative_colour_channel_is_255() {
        let src = [vertex([0; 3], [10; 4])];
        let mut dst = [vertex([0; 3], [0; 4])];
        fade_vertex_colors(&blend(-4.0, -4.0, 0.0), &src, &mut dst);
        assert_eq!(dst[0].color, [255; 4]);
    }

    #[test]
    fn translation_moves_by_the_eased_offset() {
        let state = Translation {
            start: Vec3::new(0.0, 0.0, 0.0),
            end: Vec3::new(16.0, -16.0, 8.0),
            time: 1.0,
            duration: 2.0,
        };
        let src = [vertex([10, 10, 10], [0; 4])];
        let mut dst = [vertex([0; 3], [9; 4])];
        translate_vertices(&state, Easing::Linear, &src, &mut dst);
        assert_eq!(dst[0].position, [18, 2, 14]);
        translate_vertices(&state, Easing::Quartic, &src, &mut dst);
        assert_eq!(dst[0].position, [11, 9, 10]);
        assert_eq!(dst[0].color, [9; 4]);
    }

    #[test]
    fn an_offset_changes_one_axis() {
        let state = Offset {
            from: 10.0,
            to: 20.0,
            time: 1.0,
            duration: 2.0,
        };
        let src = [vertex([1, 2, 3], [0; 4])];
        let mut dst = [vertex([7, 7, 7], [0; 4])];
        offset_vertices(&state, Axis::Z, &src, &mut dst);
        assert_eq!(dst[0].position, [7, 7, 18]);
        offset_vertices(&state, Axis::Y, &src, &mut dst);
        assert_eq!(dst[0].position, [7, 17, 18]);
    }

    #[test]
    fn raising_vertices_changes_their_height_alone_and_wraps() {
        let src = [vertex([1, 2, 3], [4; 4]), vertex([1, 32_700, 3], [4; 4])];
        let mut dst = [vertex([7, 7, 7], [9; 4]); 3];
        raise_vertices(100, &src, &mut dst);
        assert_eq!(dst[0], vertex([7, 102, 7], [9; 4]));
        assert_eq!(dst[1].position, [7, -32_736, 7]);
        assert_eq!(dst[2].position, [7, 7, 7], "beyond the source");
        raise_vertices(-100, &src, &mut dst);
        assert_eq!(dst[0].position[1], -98);
    }

    #[test]
    fn colour_and_alpha_kernels_write_the_destination() {
        let mut dst = [vertex([0; 3], [1, 2, 3, 4]); 2];
        lerp_vertex_colors(&blend(0.0, 100.0, 1.0), &mut dst);
        assert_eq!(dst[1].color, [50; 4]);
        lerp_vertex_alpha(&blend(0.0, 100.0, 0.5), &mut dst);
        assert_eq!(dst[0].color, [50, 50, 50, 25]);
        let src = [vertex([0; 3], [200, 100, 50, 10]); 2];
        scale_vertex_colors(&blend(0.0, 255.0, 1.0), &src, &mut dst);
        assert_eq!(dst[0].color, [100, 50, 25, 5]);
    }
}
