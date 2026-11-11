//! Point-light vertex lighting: the nearest map lights shade the model's
//! vertices, with a falloff in fixed-point arithmetic.
//!
//! Ported from `core2/1EE8100.c` (6 functions) and `overlays/tr/angler.c`
//! (2 functions), decomp `dd255b2`.
//!
//! # What the original does
//!
//! The model renderer calls a lighting mode through a table of callbacks
//! (`D_80123030`): a *begin* callback before the model's geometry, which
//! prepares the light data, and, for this mode, the shading in the same call
//! (`func_8010EECC`). The mode gathers the map lights whose flag 1 is set
//! and which reach the model's bounding sphere, keeps the nearest ones in
//! a buffer sorted by distance (`func_8010E81C`), and converts each into the
//! model's space: the position (truncated to whole units), the inner radius
//! times 256, the outer radius squared, and the falloff factor
//! 16384 / (outer - inner) (`func_8010E924`). The shading then gives every
//! vertex (except those with flag 0x1000) the ambient colour plus the light
//! colours, weighted by a falloff that is 1 inside the inner radius and falls
//! linearly to 0 at the outer one, times the vertex's base colour, clamped
//! to 255 (`func_8010EBE4`). The light buffer has room for
//! [`BUFFER_CAPACITY`] entries behind its header; the limit of one draw is
//! an argument of the callback.
//!
//! The Angler's overlay (`overlays/tr/angler.c`) is a copy of the two
//! callback functions with one more light: the callback's argument is packed
//! (the limit in the high half, a light handle in the low half), and that
//! light is inserted first with its distance set to -1, so no nearer light
//! can push it out. It is the lure's own light of the boss.
//!
//! # Rust shape
//!
//! [`PointLights`] is the draw state `D_80137080` with its entries
//! (`D_8013709C`). One method, [`PointLights::begin`], is both callbacks:
//! `func_8010EECC` (no pinned light) and `trangler_entrypoint_0` (the caller
//! unpacks the argument; the limit is a `u16`, so its absolute value is
//! itself), and [`PointLights::gather`] is `func_8010EACC` and
//! `func_80800000_trangler`. The adapter of the overlay unpacks.
//!
//! | Original | Rust |
//! |---|---|
//! | `D_80137080` + 0x00 | [`PointLights::model`] |
//! | `D_80137084` | [`PointLights::ambient`] |
//! | `D_80137080` + 0x10, 0x11 | [`PointLights::is_bone_transformed`], [`PointLights::count`] |
//! | `D_80137080` + 0x14, 0x18 | the cursor and the limit of [`PointLights::entries`] |
//! | `D_8013709C` | [`PointLights::entries`] |
//!
//! # Equivalence decisions
//!
//! - **The matrix stack** is the original's global one; the callbacks push
//!   the inverse of the draw's transform (`func_800DF900`) while they convert
//!   the lights and pop it afterwards. The port takes the stack as an
//!   argument.
//! - **The light buffer** has [`BUFFER_CAPACITY`] entries, the room behind
//!   `D_8013709C` before the next symbol of the build. The original does not
//!   check the limit a caller passes against it; a limit above the room
//!   writes into the next globals (the environment-map state). The port
//!   panics at the first entry that does not exist (category G; the callers
//!   pass the limit a caller of the model renderer chose: unknown whether
//!   one above 9 is reachable).
//! - **Float to integer**: the conversions of the light's position, inner
//!   radius, squared radius and falloff are truncating (`truncate_to_i32`, a
//!   stop of the console is a panic): a light of a model whose scale is 0 has
//!   no valid conversion.
//! - **The shading sums** are 32-bit integers that wrap, as in the original.
//!   `sqrtf` of the squared distance is taken on the converted float.
//! - **The pinned light** of the Angler: the original writes the -1 through
//!   the result of `func_8010E924` without testing it; if the light is out of
//!   reach or the buffer has no room, that is a write to address 0x24 and the
//!   console stops. The port panics. The pinned light is also found again by
//!   the loop over the map's lights if its flag 1 is set, so it can be in the
//!   buffer twice (once with -1).
//! - **`func_8010E810`** returns the address of the draw state, which the
//!   overlay pokes into by offsets. The port passes the state itself; the
//!   method [`PointLights::state`] stands for the function.
//! - **`func_800DF8D4`** is called without its argument (category D, see
//!   [`super::model_target`]).

use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{IntVec3, Vec3};

use super::light_list::{LightId, LightList, PointLight};
use super::light_set::reserve_sorted;
use super::model_target::{LightingTarget, PackedVertex, VERTEX_SKIPPED_FLAG};
use crate::model::settings::apply_inverse_of_draw_transform;

/// The entries the light buffer `D_8013709C` has room for.
pub const BUFFER_CAPACITY: usize = 9;

/// A map light of flag 1 in the model's space: position, inner radius times
/// 256, outer radius squared, falloff factor, colour and distance to the
/// model (the sort key).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ModelSpaceLight {
    /// The position in the model's space, in whole units (`+0x00`).
    pub position: [i32; 3],
    /// The inner radius times 256 (`+0x0C`).
    pub inner: i32,
    /// The outer radius squared (`+0x10`).
    pub radius_squared: i32,
    /// 16384 divided by the width of the falloff ring (`+0x14`).
    pub falloff: i32,
    /// The light's colour (`+0x18`).
    pub color: [i32; 3],
    /// The distance of the light to the centre of the model (`+0x24`), or
    /// -1 for the pinned light.
    pub distance: f32,
}

/// The state of the point-light mode (`D_80137080` and the buffer behind it).
#[derive(Debug, Clone, PartialEq)]
pub struct PointLights {
    /// The word of the render context the mode was begun with (`+0x00`).
    pub model: u32,
    /// The ambient colour (`D_80137084`).
    pub ambient: IntVec3,
    /// Whether the draw has bone matrices and no animation block (`+0x10`).
    bone_transformed: bool,
    /// The number of lights the last gather found (`+0x11`).
    count: u8,
    entries: [ModelSpaceLight; BUFFER_CAPACITY],
    cursor: usize,
    limit: usize,
}

impl Default for PointLights {
    fn default() -> PointLights {
        PointLights::new()
    }
}

/// The squared length of the offset of a light to a vertex, in the
/// original's order of operations.
fn squared_distance(light: &[i32; 3], vertex: &[i16; 3]) -> i32 {
    let dx = light[0].wrapping_sub(i32::from(vertex[0]));
    let dy = light[1].wrapping_sub(i32::from(vertex[1]));
    let dz = light[2].wrapping_sub(i32::from(vertex[2]));
    dx.wrapping_mul(dx)
        .wrapping_add(dy.wrapping_mul(dy))
        .wrapping_add(dz.wrapping_mul(dz))
}

impl PointLights {
    /// A state with nothing in it (zeroed memory, as at start).
    pub fn new() -> PointLights {
        PointLights {
            model: 0,
            ambient: IntVec3::default(),
            bone_transformed: false,
            count: 0,
            entries: [ModelSpaceLight::default(); BUFFER_CAPACITY],
            cursor: 0,
            limit: 0,
        }
    }

    /// A state from its parts, for code that restores a saved one.
    pub fn from_parts(
        model: u32,
        ambient: IntVec3,
        bone_transformed: bool,
        count: u8,
        entries: [ModelSpaceLight; BUFFER_CAPACITY],
        cursor: usize,
        limit: usize,
    ) -> PointLights {
        PointLights {
            model,
            ambient,
            bone_transformed,
            count,
            entries,
            cursor,
            limit,
        }
    }

    /// The draw state the overlay of the Angler writes into
    /// (`func_8010E810`).
    #[doc(alias = "func_8010E810")]
    pub fn state(&mut self) -> &mut PointLights {
        self
    }

    /// Whether the draw has bone matrices and no animation block.
    pub fn is_bone_transformed(&self) -> bool {
        self.bone_transformed
    }

    /// The number of lights the last gather found.
    pub fn count(&self) -> u8 {
        self.count
    }

    /// All the room of the buffer, also behind the cursor.
    pub fn entries(&self) -> &[ModelSpaceLight; BUFFER_CAPACITY] {
        &self.entries
    }

    /// The index of the first free entry.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The index the cursor may not pass.
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// Reserves the entry for a light at `distance`, keeping the buffer
    /// sorted nearest first (`func_8010E81C`); see
    /// [`super::light_set::LightSet::reserve_slot`] for the rules.
    ///
    /// # Panics
    ///
    /// If the limit is beyond the room of the buffer.
    #[doc(alias = "func_8010E81C")]
    pub fn reserve_entry(&mut self, distance: f32) -> Option<usize> {
        reserve_sorted(
            &mut self.entries,
            &mut self.cursor,
            self.limit,
            |entry: &ModelSpaceLight| distance < entry.distance,
        )
    }

    /// Adds a map light if it reaches the sphere of radius `radius` around
    /// `center`, converted to the model's space with the matrix on top of
    /// `stack` (`func_8010E924`). Returns the index of its entry.
    ///
    /// # Panics
    ///
    /// At a float conversion where the console stops, and if the limit is
    /// beyond the room of the buffer.
    #[doc(alias = "func_8010E924")]
    pub fn add_light(
        &mut self,
        lights: &LightList,
        id: LightId,
        stack: &MatrixStack,
        center: &Vec3,
        radius: f32,
        scale: f32,
    ) -> Option<usize> {
        let mut light_position = Vec3::default();
        lights.position(id, &mut light_position);
        let mut radii = [0.0f32; 2];
        lights.radii(id, &mut radii);
        let delta = Vec3 {
            x: light_position.x - center.x,
            y: light_position.y - center.y,
            z: light_position.z - center.z,
        };
        let distance = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
        if distance >= radii[1] + radius {
            return None;
        }
        let slot = self.reserve_entry(distance)?;
        self.entries[slot].distance = distance;
        let mut in_model = Vec3::default();
        stack.transform_point(&mut in_model, &light_position);
        // One store after the other, as the original: a stop of the console
        // at a conversion leaves the earlier stores in place.
        let entry = &mut self.entries[slot];
        entry.position[0] = truncate_to_i32(in_model.x);
        entry.position[1] = truncate_to_i32(in_model.y);
        entry.position[2] = truncate_to_i32(in_model.z);
        radii[0] /= scale;
        radii[1] /= scale;
        entry.inner = truncate_to_i32(radii[0] * 256.0);
        entry.radius_squared = truncate_to_i32(radii[1] * radii[1]);
        entry.falloff = truncate_to_i32(16384.0 / (radii[1] - radii[0]));
        let mut color = bt_core::math::color::IntRgb::default();
        lights.color_or_black(id, &mut color);
        entry.color = [color.r, color.g, color.b];
        Some(slot)
    }

    /// Collects the lights for the model: the limit of this draw is
    /// `limit.abs()` entries behind the cursor, the lights of flag 1 are
    /// added with [`PointLights::add_light`] after the pinned light, if any
    /// (`func_8010EACC`, `func_80800000_trangler`), and the count is stored.
    ///
    /// # Panics
    ///
    /// As [`PointLights::add_light`]; and if the pinned light finds no room
    /// (the original writes through a NULL pointer).
    #[doc(alias = "func_8010EACC")]
    #[doc(alias = "func_80800000_trangler")]
    pub fn gather(
        &mut self,
        lights: &LightList,
        stack: &mut MatrixStack,
        target: &LightingTarget,
        limit: i32,
        pinned: Option<LightId>,
    ) {
        self.limit = self
            .cursor
            .wrapping_add(limit.wrapping_abs() as u32 as usize);
        let (center, radius) = target.sphere_in_view(stack);
        let scale = target.context.scale;
        apply_inverse_of_draw_transform(stack, target.context);
        if let Some(id) = pinned {
            let slot = self
                .add_light(lights, id, stack, &center, radius, scale)
                .expect("the pinned light has room (the original writes through NULL)");
            self.entries[slot].distance = -1.0;
        }
        let predicate = |light: &PointLight, mask: i32| light.masked_flags(mask as u32) != 0;
        let mut id = lights.find_first(predicate, 1);
        while id != 0 {
            self.add_light(lights, LightId(id), stack, &center, radius, scale);
            id = lights.find_next(id, predicate, 1);
        }
        self.count = self.cursor as u8;
        stack.pop();
    }

    /// Lights the vertices of the model: ambient plus the falloff-weighted
    /// light colours, times the base colour (`func_8010EBE4`). Vertices with
    /// the skip flag keep their colour.
    ///
    /// # Panics
    ///
    /// If `colors` has fewer entries than `vertices`, or at a float
    /// conversion where the console stops.
    #[doc(alias = "func_8010EBE4")]
    pub fn shade(&self, vertices: &mut [N64Vertex], colors: &[PackedVertex]) {
        if self.count != 0 {
            for (index, vertex) in vertices.iter_mut().enumerate() {
                if vertex.flags & VERTEX_SKIPPED_FLAG != 0 {
                    continue;
                }
                let base = colors[index].color;
                let mut sum = [self.ambient.x, self.ambient.y, self.ambient.z];
                for light in &self.entries[..self.cursor] {
                    let distance_squared = squared_distance(&light.position, &vertex.position);
                    if distance_squared < light.radius_squared {
                        let distance = truncate_to_i32((distance_squared as f32).sqrt() * 256.0);
                        let mut falloff = 0x10000i32;
                        if light.inner < distance {
                            let attenuation = 0x4000i32.wrapping_sub(
                                light
                                    .falloff
                                    .wrapping_mul(distance.wrapping_sub(light.inner))
                                    >> 8,
                            );
                            falloff = attenuation.wrapping_shl(16);
                            falloff >>= 14;
                        }
                        for (channel, total) in sum.iter_mut().enumerate() {
                            *total = total
                                .wrapping_add(light.color[channel].wrapping_mul(falloff) >> 16);
                        }
                    }
                }
                for (channel, total) in sum.iter().enumerate() {
                    let mut value = (i32::from(base[channel]).wrapping_mul(*total)) >> 8;
                    if value >= 256 {
                        value = 255;
                    }
                    vertex.color[channel] = value as u8;
                }
            }
        } else {
            let ambient = [self.ambient.x, self.ambient.y, self.ambient.z];
            for (index, vertex) in vertices.iter_mut().enumerate() {
                if vertex.flags & VERTEX_SKIPPED_FLAG != 0 {
                    continue;
                }
                let base = colors[index].color;
                for channel in 0..3 {
                    vertex.color[channel] =
                        (i32::from(base[channel]).wrapping_mul(ambient[channel]) >> 8) as u8;
                }
            }
        }
    }

    /// The begin callback of the mode: gathers the lights for the model,
    /// takes the map's ambient colour, and shades the model's vertices
    /// (`func_8010EECC`, `trangler_entrypoint_0`).
    ///
    /// # Panics
    ///
    /// As [`PointLights::gather`] and [`PointLights::shade`].
    #[doc(alias = "func_8010EECC")]
    #[doc(alias = "trangler_entrypoint_0")]
    #[allow(clippy::too_many_arguments)]
    pub fn begin(
        &mut self,
        lights: &LightList,
        stack: &mut MatrixStack,
        target: &LightingTarget,
        limit: i32,
        pinned: Option<LightId>,
        vertices: &mut [N64Vertex],
        colors: &[PackedVertex],
    ) {
        self.model = target.context_word;
        self.bone_transformed = target.is_bone_transformed();
        self.cursor = 0;
        self.gather(lights, stack, target, limit, pinned);
        lights.copy_map_ambient_color(&mut self.ambient);
        self.shade(vertices, colors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_light_state() -> PointLights {
        let mut entries = [ModelSpaceLight::default(); BUFFER_CAPACITY];
        entries[0] = ModelSpaceLight {
            position: [0, 0, 0],
            inner: 0,
            radius_squared: 10_000,
            falloff: 163,
            color: [100, 100, 100],
            distance: 1.0,
        };
        PointLights::from_parts(
            0,
            IntVec3 {
                x: 10,
                y: 20,
                z: 30,
            },
            false,
            1,
            entries,
            1,
            BUFFER_CAPACITY,
        )
    }

    fn vertex_at(x: i16) -> N64Vertex {
        N64Vertex {
            position: [x, 0, 0],
            flags: 0,
            texture: [0, 0],
            color: [0; 4],
        }
    }

    #[test]
    fn a_light_in_reach_is_added_with_its_falloff() {
        let state = one_light_state();
        let mut vertices = [vertex_at(50)];
        let colors = [PackedVertex {
            words: [0; 3],
            color: [200, 200, 200, 0],
        }];
        state.shade(&mut vertices, &colors);
        // distance 50 * 256, attenuation 16384 - 8150, weight 8234 * 4, light 100 * weight >> 16 = 50
        assert_eq!(vertices[0].color[..3], [46, 54, 62]);
    }

    #[test]
    fn a_vertex_beyond_the_reach_gets_the_ambient_colour_only() {
        let state = one_light_state();
        let mut vertices = [vertex_at(101)];
        let colors = [PackedVertex {
            words: [0; 3],
            color: [255, 255, 255, 0],
        }];
        state.shade(&mut vertices, &colors);
        assert_eq!(vertices[0].color[..3], [9, 19, 29]);
    }

    #[test]
    fn a_skipped_vertex_keeps_its_colour() {
        let state = one_light_state();
        let mut vertices = [vertex_at(0)];
        vertices[0].flags = VERTEX_SKIPPED_FLAG;
        vertices[0].color = [1, 2, 3, 4];
        let colors = [PackedVertex::default()];
        state.shade(&mut vertices, &colors);
        assert_eq!(vertices[0].color, [1, 2, 3, 4]);
    }

    #[test]
    fn nearer_lights_come_first_and_a_full_buffer_drops_the_farthest() {
        let mut state = PointLights::new();
        state.limit = 2;
        for distance in [5.0f32, 1.0, 3.0] {
            let slot = state.reserve_entry(distance).expect("room");
            state.entries[slot].distance = distance;
        }
        assert_eq!(state.entries[0].distance, 1.0);
        assert_eq!(state.entries[1].distance, 3.0);
        assert_eq!(state.cursor(), 2);
        assert_eq!(state.reserve_entry(9.0), None);
    }
}
