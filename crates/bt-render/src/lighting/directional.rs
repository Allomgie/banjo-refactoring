//! Directional vertex lighting: ambient plus the lights' directions dotted
//! with the vertex normals.
//!
//! Ported from `core2/1EE7960.c` (decomp `dd255b2`): 9 of its 10 functions.
//! `func_8010E358` (the defragmentation of the light set) is dropped: Rust
//! ownership replaces the heap (D-20).
//!
//! # What the original does
//!
//! The model renderer's directional mode keeps one light set of 4 entries for
//! all draws (`D_80137074`, made at start-up by `func_8010E334`). Before a
//! draw it either copies the light set of the actor that asks for it, or
//! fills its own with the lights around the model's bounding sphere
//! (`func_8010E204`, a negative limit adds the map's directional light too).
//! It then prepares the draw (`func_8010E070`): the lights' directions are
//! moved into the model's space with the inverse rotation of the matrix on top
//! of the stack, unless the draw has bone matrices (then every geometry
//! command does it per bone, `func_8010E3C4`), normalised to length 256, and,
//! with two lights or more, each light's colour is scaled by one minus its
//! share of the total distance, so that the nearer light is stronger.
//! The geometry callback (`func_8010E4C4`) lights a range of vertices: the
//! ambient colour plus, for each light, the dot product of the light's
//! direction with the vertex's normal (when it is positive) times the light's
//! colour, summed in 16-bit accumulators in the packed vertex, times the
//! packed vertex's base colour, clamped to 255; with no light only the
//! ambient colour times the base colour.
//!
//! # Rust shape
//!
//! [`DirectionalLighting`] is the draw state `D_80137060` together with the
//! light set `D_80137074`. The pointers `D_80137078` and `D_8013707C`, which
//! point to the first entry and the end of the set's entries, are a range of
//! entry indices ([`DirectionalLighting::lights`]); NULL is `None`. The
//! arrays the geometry callback reads and writes (the vertex block, the
//! normals, the packed vertices) are slices.
//!
//! | Original | Rust |
//! |---|---|
//! | `D_80137060` + 0x00 | [`DirectionalLighting::model`] |
//! | `D_80137064` | [`DirectionalLighting::ambient`] |
//! | `D_80137060` + 0x10, 0x11 | [`DirectionalLighting::is_bone_transformed`], [`DirectionalLighting::count`] |
//! | `D_80137074` | [`DirectionalLighting::light_set`] |
//! | `D_80137078`, `D_8013707C` | [`DirectionalLighting::lights`] |
//!
//! # Equivalence decisions
//!
//! - **`func_8010E358`** hands the light set to the heap defragmentation
//!   and keeps the new address; with Rust ownership there is nothing to
//!   move. It is not ported (the mapping should list it as replaced by the
//!   standard library).
//! - **`func_800DF8D4`** is called without its argument (category D, see
//!   [`super::model_target`]).
//! - **Float to integer**: the lights' directions in the geometry callback
//!   and the scaled colours are truncated (`truncate_to_i32`, a stop of the
//!   console is a panic).
//! - **16-bit accumulators**: the sums in the packed vertex wrap at 16 bits
//!   as the `s16` stores do.
//! - **The light set** may be missing when the mode is used (the original
//!   reads NULL); the port panics. \[A\]: the renderer creates the set before
//!   the first draw.
//! - **`func_8010E390`** frees the set and clears the pointer; its result
//!   is a leftover.

use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{IntVec3, Vec3, length, set_length};
use std::ops::Range;

use super::light_list::LightList;
use super::light_set::LightSet;
use super::model_target::{ContextHandle, LightingTarget, PackedVertex, is_bone_transformed};

/// The entries the light set of the mode has room for.
pub const LIGHT_SET_CAPACITY: usize = 4;

/// The length a light's direction is scaled to in the model's space.
pub const DIRECTION_LENGTH: f32 = 256.0;

/// The state of the directional mode.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectionalLighting {
    /// The render context the mode was begun with; `None` after the end
    /// callback (`D_80137060` + 0x00).
    pub model: Option<ContextHandle>,
    /// The ambient colour (`D_80137064`).
    pub ambient: IntVec3,
    /// Whether the draw has bone matrices and no animation block (`+0x10`).
    bone_transformed: bool,
    /// The number of lights of the draw (`+0x11`).
    count: u8,
    light_set: Option<LightSet>,
    lights: Option<Range<usize>>,
}

/// The fields of a [`DirectionalLighting`], for code that restores a saved
/// state ([`DirectionalLighting::from_parts`]).
#[derive(Debug, Clone, PartialEq)]
pub struct DirectionalLightingParts {
    /// The render context the mode was begun with.
    pub model: Option<ContextHandle>,
    /// The ambient colour.
    pub ambient: IntVec3,
    /// Whether the draw has bone matrices and no animation block.
    pub bone_transformed: bool,
    /// The number of lights of the draw.
    pub count: u8,
    /// The light set.
    pub light_set: Option<LightSet>,
    /// The range of the light set's entries the draw uses.
    pub lights: Option<Range<usize>>,
}

impl Default for DirectionalLighting {
    fn default() -> DirectionalLighting {
        DirectionalLighting::new()
    }
}

impl DirectionalLighting {
    /// A state of zeroed memory: no light set.
    pub fn new() -> DirectionalLighting {
        DirectionalLighting {
            model: None,
            ambient: IntVec3::default(),
            bone_transformed: false,
            count: 0,
            light_set: None,
            lights: None,
        }
    }

    /// A state from its parts, for code that restores a saved one.
    pub fn from_parts(parts: DirectionalLightingParts) -> DirectionalLighting {
        let DirectionalLightingParts {
            model,
            ambient,
            bone_transformed,
            count,
            light_set,
            lights,
        } = parts;
        DirectionalLighting {
            model,
            ambient,
            bone_transformed,
            count,
            light_set,
            lights,
        }
    }

    /// Whether the draw has bone matrices and no animation block.
    pub fn is_bone_transformed(&self) -> bool {
        self.bone_transformed
    }

    /// The number of lights of the draw.
    pub fn count(&self) -> u8 {
        self.count
    }

    /// The range of the light set's entries the draw uses: from the first
    /// entry to the end of those in use; `None` before the first draw and
    /// after the end callback.
    pub fn lights(&self) -> Option<Range<usize>> {
        self.lights.clone()
    }

    /// Makes the light set, with room for [`LIGHT_SET_CAPACITY`] entries
    /// (`func_8010E334`).
    #[doc(alias = "func_8010E334")]
    pub fn create_light_set(&mut self, lights: &LightList) {
        self.light_set = Some(LightSet::new(LIGHT_SET_CAPACITY, lights));
    }

    /// Frees the light set (`func_8010E390`).
    #[doc(alias = "func_8010E390")]
    pub fn free_light_set(&mut self) {
        if let Some(set) = self.light_set.take() {
            set.release();
        }
    }

    /// The light set, if there is one (`func_8010E3B8`).
    #[doc(alias = "func_8010E3B8")]
    pub fn light_set(&self) -> Option<&LightSet> {
        self.light_set.as_ref()
    }

    /// Fills the light set with the lights around the model's bounding
    /// sphere; a negative `limit` adds the map's directional light too, and
    /// the limit of entries is its absolute value (`func_8010E204`).
    ///
    /// # Panics
    ///
    /// If there is no light set, and as [`LightSet::gather`].
    #[doc(alias = "func_8010E204")]
    pub fn gather(
        &mut self,
        lights: &LightList,
        stack: &MatrixStack,
        target: &LightingTarget,
        limit: i32,
    ) {
        let set = self.light_set.as_mut().expect("the light set exists");
        set.set_limit(
            usize::try_from(limit.wrapping_abs()).expect("the limit of a light set is 0 or more"),
        );
        let (center, radius) = target.sphere_in_view(stack);
        set.gather(lights, &center, radius);
        if limit < 0 {
            set.add_directional_light(lights);
        }
        set.set_ambient_to_map_color(lights);
    }

    /// Prepares the draw from the light set: the count, the range of
    /// entries, the directions in the model's space and of length 256, the
    /// weighted colours and the ambient colour (`func_8010E070`).
    ///
    /// # Panics
    ///
    /// If there is no light set, and at a float conversion where the console
    /// stops.
    #[doc(alias = "func_8010E070")]
    pub fn prepare(&mut self, stack: &MatrixStack) {
        let set = self.light_set.as_mut().expect("the light set exists");
        self.count = set.len() as u8;
        self.lights = Some(0..set.entries().len());
        if !self.bone_transformed {
            for light in set.entries_mut() {
                let direction = light.direction;
                stack.transform_direction_column_vector(&mut light.direction, &direction);
                set_length(&mut light.direction, DIRECTION_LENGTH);
            }
        }
        if self.count >= 2 {
            let mut total = 0.0f32;
            for light in set.entries() {
                total += light.distance;
            }
            total = 1.0 / total;
            for light in set.entries_mut() {
                let scale = 1.0 - light.distance * total;
                light.color.x = truncate_to_i32(light.color.x as f32 * scale);
                light.color.y = truncate_to_i32(light.color.y as f32 * scale);
                light.color.z = truncate_to_i32(light.color.z as f32 * scale);
            }
        }
        set.copy_ambient_to(&mut self.ambient);
    }

    /// The begin callback of the mode: copies the light set `source` if
    /// there is one, or else gathers the lights for the model, and prepares
    /// the draw (`func_8010E2C4`).
    ///
    /// # Panics
    ///
    /// As [`DirectionalLighting::gather`] and
    /// [`DirectionalLighting::prepare`].
    #[doc(alias = "func_8010E2C4")]
    pub fn begin(
        &mut self,
        lights: &LightList,
        stack: &MatrixStack,
        target: &LightingTarget,
        limit: i32,
        source: Option<&LightSet>,
    ) {
        self.model = Some(target.handle);
        self.bone_transformed = is_bone_transformed(target.context);
        match source {
            Some(source) => self
                .light_set
                .as_mut()
                .expect("the light set exists")
                .copy_from(source),
            None => self.gather(lights, stack, target, limit),
        }
        self.prepare(stack);
    }

    /// The direction of a light moved into the space of a bone: rotated by
    /// the matrix, scaled to length 256 and truncated; zero for a zero
    /// direction (`func_8010E3C4`).
    ///
    /// # Panics
    ///
    /// At a float conversion where the console stops.
    #[doc(alias = "func_8010E3C4")]
    pub fn direction_in_bone_space(matrix: &Mat4, direction: &Vec3) -> IntVec3 {
        let mut rotated = Vec3::default();
        bt_core::math::matrix::transform_direction_column_vector(&mut rotated, matrix, direction);
        let magnitude = length(&rotated);
        if magnitude > 0.0 {
            let scale = DIRECTION_LENGTH / magnitude;
            IntVec3 {
                x: truncate_to_i32(rotated.x * scale),
                y: truncate_to_i32(rotated.y * scale),
                z: truncate_to_i32(rotated.z * scale),
            }
        } else {
            IntVec3::default()
        }
    }

    /// Lights `count` vertices from index `cursor` on and returns the cursor
    /// behind them: the ambient colour plus the lights dotted with the
    /// normals, times the base colour of the packed vertices
    /// (`func_8010E4C4`, whose cursor is an `int *` it advances first).
    /// `matrix` is the matrix of the geometry command, used when the draw is
    /// bone-transformed.
    ///
    /// # Panics
    ///
    /// If the arrays are too short for the range, or the light set is
    /// missing, and at a float conversion where the console stops.
    #[doc(alias = "func_8010E4C4")]
    pub fn light_vertices(
        &self,
        matrix: &Mat4,
        cursor: usize,
        count: usize,
        vertices: &mut [N64Vertex],
        normals: &[[u8; 4]],
        colors: &mut [PackedVertex],
    ) -> usize {
        let range = cursor..cursor + count;
        let colors = &mut colors[range.clone()];
        if self.count != 0 {
            for color in colors.iter_mut() {
                color.words = [
                    self.ambient.x as i16,
                    self.ambient.y as i16,
                    self.ambient.z as i16,
                ];
            }
            if let Some(lights) = &self.lights {
                let set = self.light_set.as_ref().expect("the light set exists");
                for light in &set.slots()[lights.clone()] {
                    let direction = if self.bone_transformed {
                        Self::direction_in_bone_space(matrix, &light.direction)
                    } else {
                        IntVec3 {
                            x: truncate_to_i32(light.direction.x),
                            y: truncate_to_i32(light.direction.y),
                            z: truncate_to_i32(light.direction.z),
                        }
                    };
                    let light_color = [light.color.x, light.color.y, light.color.z];
                    for (normal, color) in normals[range.clone()].iter().zip(colors.iter_mut()) {
                        let value = direction
                            .x
                            .wrapping_mul(i32::from(normal[0] as i8))
                            .wrapping_add(direction.y.wrapping_mul(i32::from(normal[1] as i8)))
                            .wrapping_add(direction.z.wrapping_mul(i32::from(normal[2] as i8)));
                        if value > 0 {
                            for (word, &channel) in color.words.iter_mut().zip(&light_color) {
                                let added = value.wrapping_mul(channel) >> 15;
                                *word = i32::from(*word).wrapping_add(added) as i16;
                            }
                        }
                    }
                }
            }
            for (vertex, color) in vertices[range].iter_mut().zip(colors.iter()) {
                for ((out, &word), &base) in
                    vertex.color.iter_mut().zip(&color.words).zip(&color.color)
                {
                    let value = i32::from(word).wrapping_mul(i32::from(base)) >> 8;
                    *out = if value >= 256 { 255 } else { value as u8 };
                }
            }
        } else {
            let ambient = [self.ambient.x, self.ambient.y, self.ambient.z];
            for (vertex, color) in vertices[range].iter_mut().zip(colors.iter()) {
                for ((out, &base), &ambient) in
                    vertex.color.iter_mut().zip(&color.color).zip(&ambient)
                {
                    *out = (i32::from(base).wrapping_mul(ambient) >> 8) as u8;
                }
            }
        }
        cursor + count
    }

    /// The end callback: clears the model and the range of lights
    /// (`func_8010E7F4`).
    #[doc(alias = "func_8010E7F4")]
    pub fn end(&mut self) {
        self.model = None;
        self.lights = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_direction_in_bone_space_has_length_256() {
        let mut identity = Mat4::default();
        for i in 0..4 {
            identity.rows[i][i] = 1.0;
        }
        let out = DirectionalLighting::direction_in_bone_space(
            &identity,
            &Vec3 {
                x: 3.0,
                y: 0.0,
                z: 4.0,
            },
        );
        assert_eq!(
            out,
            IntVec3 {
                x: 153,
                y: 0,
                z: 204
            }
        );
        let zero = DirectionalLighting::direction_in_bone_space(&identity, &Vec3::default());
        assert_eq!(zero, IntVec3::default());
    }

    #[test]
    fn without_lights_the_vertices_get_the_ambient_colour_times_the_base() {
        let state = DirectionalLighting::from_parts(DirectionalLightingParts {
            model: None,
            ambient: IntVec3 {
                x: 128,
                y: 64,
                z: 255,
            },
            bone_transformed: false,
            count: 0,
            light_set: None,
            lights: None,
        });
        let mut vertices = vec![
            N64Vertex {
                position: [0; 3],
                flags: 0,
                texture: [0; 2],
                color: [0; 4],
            };
            3
        ];
        let normals = vec![[0u8; 4]; 3];
        let mut colors = vec![
            PackedVertex {
                words: [0; 3],
                color: [200, 200, 200, 0],
            };
            3
        ];
        let cursor =
            state.light_vertices(&Mat4::default(), 1, 2, &mut vertices, &normals, &mut colors);
        assert_eq!(cursor, 3);
        assert_eq!(vertices[0].color, [0; 4]);
        assert_eq!(vertices[2].color[..3], [100, 50, 199]);
    }

    #[test]
    fn the_end_callback_clears_the_model_and_the_range() {
        let mut state = DirectionalLighting::from_parts(DirectionalLightingParts {
            model: Some(ContextHandle(5)),
            ambient: IntVec3::default(),
            bone_transformed: true,
            count: 2,
            light_set: None,
            lights: Some(0..1),
        });
        state.end();
        assert_eq!(state.model, None);
        assert_eq!(state.lights(), None);
    }
}
