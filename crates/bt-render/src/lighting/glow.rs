//! Additive point-light glow: the brightest map lights are added onto the
//! vertex colours of a model.
//!
//! Ported from `core2/1EE8B70.c` (4 functions, decomp `dd255b2`).
//!
//! # What the original does
//!
//! The mode is a sibling of [`super::point_lights`] for the map lights with
//! flag 2 (glowing things). Per draw it ranks the lights that reach the
//! model's bounding sphere by their brightness (the sum of the colour channels
//! times one minus the distance over the reach, as a whole number) in a small
//! buffer, brightest first (`func_8010F280`), converts the lights to the
//! model's space as the point-light mode does (`func_8010F384`), and then
//! *adds* their weighted colours to the vertex's base colour, instead of
//! multiplying it (`func_8010F68C`). A bit in the vertex block's count word
//! (`dirty`) remembers that the vertices carry added colour: when a later
//! draw has no light, the base colours are copied back once and the bit is
//! cleared.
//!
//! # Rust shape
//!
//! [`Glow`] is the draw state `D_80137240` with its entries (`D_80137250`).
//! The vertex block's dirty bit comes in as a `&mut bool` (the adapter, and
//! the renderer, keep it in the block's count word). The begin callback
//! (`func_8010F950`) is [`Glow::begin`].
//!
//! # Equivalence decisions
//!
//! - **The buffer** has room for [`BUFFER_CAPACITY`] entries (the space
//!   before the next symbol of the build); the limit a caller passes is not
//!   checked against it, and the port panics at the first entry beyond it
//!   (category G, as for the point-light mode).
//! - **The brightness** is converted from float to a whole number with
//!   truncation, a stop of the console is a panic.
//! - **The weights** are 32-bit integers that wrap; unlike
//!   [`super::point_lights`], this mode takes the weight as `term << 2` and
//!   skips the `sqrtf` for a squared distance of 0.
//! - **`func_8010F384` and `func_8010F68C`** declare their arguments in a way
//!   that hides that the second argument of the first (`param_2`) is unused
//!   and that the vertex block's count word holds the dirty bit in its lowest
//!   bit (category D).
//! - **The count of the draw** (`D_80137244`) is an `int` in the original;
//!   the port keeps it as `i32`.

use bt_assets::model::N64Vertex;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::Vec3;

use super::light_list::{LightId, LightList, PointLight};
use super::light_set::reserve_sorted;
use super::model_target::{LightingTarget, PackedVertex, VERTEX_SKIPPED_FLAG};
use crate::model::settings::apply_inverse_of_draw_transform;

/// The entries the buffer `D_80137250` has room for.
pub const BUFFER_CAPACITY: usize = 5;

/// The flag of a map light that makes the glow mode use it.
pub const GLOW_LIGHT_FLAG: i32 = 2;

/// A map light in the model's space with its brightness (the sort key).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GlowLight {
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
    /// The brightness of the light for the model (`+0x24`).
    pub brightness: i32,
}

/// The state of the glow mode (`D_80137240` and the buffer behind it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Glow {
    /// The word of the render context the mode was begun with (`+0x00`).
    pub model: u32,
    /// The number of lights the last gather found (`D_80137244`).
    count: i32,
    entries: [GlowLight; BUFFER_CAPACITY],
    cursor: usize,
    limit: usize,
}

impl Default for Glow {
    fn default() -> Glow {
        Glow::new()
    }
}

impl Glow {
    /// A state with nothing in it (zeroed memory, as at start).
    pub fn new() -> Glow {
        Glow {
            model: 0,
            count: 0,
            entries: [GlowLight::default(); BUFFER_CAPACITY],
            cursor: 0,
            limit: 0,
        }
    }

    /// A state from its parts, for code that restores a saved one.
    pub fn from_parts(
        model: u32,
        count: i32,
        entries: [GlowLight; BUFFER_CAPACITY],
        cursor: usize,
        limit: usize,
    ) -> Glow {
        Glow {
            model,
            count,
            entries,
            cursor,
            limit,
        }
    }

    /// The number of lights the last gather found.
    pub fn count(&self) -> i32 {
        self.count
    }

    /// All the room of the buffer, also behind the cursor.
    pub fn entries(&self) -> &[GlowLight; BUFFER_CAPACITY] {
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

    /// Reserves the entry for a light of `brightness`, keeping the buffer
    /// sorted brightest first (`func_8010F280`); see
    /// [`super::light_set::LightSet::reserve_slot`] for the rules.
    ///
    /// # Panics
    ///
    /// If the limit is beyond the room of the buffer.
    #[doc(alias = "func_8010F280")]
    pub fn reserve_entry(&mut self, brightness: i32) -> Option<usize> {
        reserve_sorted(
            &mut self.entries,
            &mut self.cursor,
            self.limit,
            |entry: &GlowLight| entry.brightness < brightness,
        )
    }

    /// Collects the lights of flag 2 that reach the model, ranked by
    /// brightness, and stores their count (`func_8010F384`). The limit of
    /// this draw is `limit.abs()` entries behind the cursor.
    ///
    /// # Panics
    ///
    /// At a float conversion where the console stops, and if the limit is
    /// beyond the room of the buffer.
    #[doc(alias = "func_8010F384")]
    pub fn gather(
        &mut self,
        lights: &LightList,
        stack: &mut MatrixStack,
        target: &LightingTarget,
        limit: i32,
    ) {
        self.limit = self
            .cursor
            .wrapping_add(limit.wrapping_abs() as u32 as usize);
        let (center, radius) = target.sphere_in_view(stack);
        let scale = target.context.scale;
        apply_inverse_of_draw_transform(stack, target.context);
        let predicate = |light: &PointLight, mask: i32| light.masked_flags(mask as u32) != 0;
        let mut id = lights.find_first(predicate, GLOW_LIGHT_FLAG);
        while id != 0 {
            self.gather_light(lights, LightId(id), stack, &center, radius, scale);
            id = lights.find_next(id, predicate, GLOW_LIGHT_FLAG);
        }
        self.count = self.cursor as i32;
        stack.pop();
    }

    fn gather_light(
        &mut self,
        lights: &LightList,
        id: LightId,
        stack: &MatrixStack,
        center: &Vec3,
        radius: f32,
        scale: f32,
    ) {
        let mut light_position = Vec3::default();
        lights.position(id, &mut light_position);
        let mut range = [0.0f32; 2];
        lights.radii(id, &mut range);
        let delta = Vec3 {
            x: light_position.x - center.x,
            y: light_position.y - center.y,
            z: light_position.z - center.z,
        };
        let distance = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
        if distance >= range[1] + radius {
            return;
        }
        let mut color = IntRgb::default();
        lights.color_or_black(id, &mut color);
        let reach = range[1] + radius;
        let brightness = truncate_to_i32(
            color.r.wrapping_add(color.g).wrapping_add(color.b) as f32 * (1.0 - distance / reach),
        );
        let Some(slot) = self.reserve_entry(brightness) else {
            return;
        };
        self.entries[slot].brightness = brightness;
        let mut in_model = Vec3::default();
        stack.transform_point(&mut in_model, &light_position);
        let entry = &mut self.entries[slot];
        // One store after the other, as the original: a stop of the console
        // at a conversion leaves the earlier stores in place.
        entry.position[0] = truncate_to_i32(in_model.x);
        entry.position[1] = truncate_to_i32(in_model.y);
        entry.position[2] = truncate_to_i32(in_model.z);
        range[0] /= scale;
        range[1] /= scale;
        entry.inner = truncate_to_i32(range[0] * 256.0);
        entry.radius_squared = truncate_to_i32(range[1] * range[1]);
        entry.falloff = truncate_to_i32(16384.0 / (range[1] - range[0]));
        entry.color = [color.r, color.g, color.b];
    }

    /// Adds the lights' colours onto the base colours of the vertices, or,
    /// when there is no light, restores the base colours once if the
    /// vertices carry added colour (`func_8010F68C`). `dirty` is the bit of
    /// the vertex block's count word.
    ///
    /// # Panics
    ///
    /// If `colors` has fewer entries than `vertices`, or at a float
    /// conversion where the console stops.
    #[doc(alias = "func_8010F68C")]
    pub fn apply(&self, vertices: &mut [N64Vertex], dirty: &mut bool, colors: &[PackedVertex]) {
        if self.count != 0 {
            for (index, vertex) in vertices.iter_mut().enumerate() {
                if vertex.flags & VERTEX_SKIPPED_FLAG != 0 {
                    continue;
                }
                let base = colors[index].color;
                let mut sum = [i32::from(base[0]), i32::from(base[1]), i32::from(base[2])];
                for light in &self.entries[..self.cursor] {
                    let dx = light.position[0].wrapping_sub(i32::from(vertex.position[0]));
                    let dy = light.position[1].wrapping_sub(i32::from(vertex.position[1]));
                    let dz = light.position[2].wrapping_sub(i32::from(vertex.position[2]));
                    let distance_squared = dx
                        .wrapping_mul(dx)
                        .wrapping_add(dy.wrapping_mul(dy))
                        .wrapping_add(dz.wrapping_mul(dz));
                    if distance_squared >= light.radius_squared {
                        continue;
                    }
                    let mut distance = distance_squared;
                    if distance_squared != 0 {
                        distance = truncate_to_i32((distance_squared as f32).sqrt() * 256.0);
                    }
                    let weight = if light.inner < distance {
                        let term = 0x4000i32.wrapping_sub(
                            light
                                .falloff
                                .wrapping_mul(distance.wrapping_sub(light.inner))
                                >> 8,
                        );
                        term.wrapping_shl(2)
                    } else {
                        0x10000
                    };
                    for (channel, total) in sum.iter_mut().enumerate() {
                        *total =
                            total.wrapping_add(light.color[channel].wrapping_mul(weight) >> 16);
                    }
                }
                for (channel, total) in sum.iter().enumerate() {
                    vertex.color[channel] = (*total).min(255) as u8;
                }
            }
            *dirty = true;
        } else if *dirty {
            for (index, vertex) in vertices.iter_mut().enumerate() {
                if vertex.flags & VERTEX_SKIPPED_FLAG != 0 {
                    continue;
                }
                let base = colors[index].color;
                vertex.color[..3].copy_from_slice(&base[..3]);
            }
            *dirty = false;
        }
    }

    /// The begin callback of the mode: gathers the lights for the model and
    /// adds them onto its vertices (`func_8010F950`).
    ///
    /// # Panics
    ///
    /// As [`Glow::gather`] and [`Glow::apply`].
    #[doc(alias = "func_8010F950")]
    #[allow(clippy::too_many_arguments)]
    pub fn begin(
        &mut self,
        lights: &LightList,
        stack: &mut MatrixStack,
        target: &LightingTarget,
        limit: i32,
        vertices: &mut [N64Vertex],
        dirty: &mut bool,
        colors: &[PackedVertex],
    ) {
        self.model = target.context_word;
        self.cursor = 0;
        self.gather(lights, stack, target, limit);
        self.apply(vertices, dirty, colors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glow_with_one_light(color: [i32; 3]) -> Glow {
        let mut entries = [GlowLight::default(); BUFFER_CAPACITY];
        entries[0] = GlowLight {
            position: [0, 0, 0],
            inner: 0,
            radius_squared: 100,
            falloff: 1,
            color,
            brightness: 1,
        };
        Glow::from_parts(0, 1, entries, 1, BUFFER_CAPACITY)
    }

    fn vertex() -> N64Vertex {
        N64Vertex {
            position: [0; 3],
            flags: 0,
            texture: [0; 2],
            color: [0; 4],
        }
    }

    #[test]
    fn the_light_colour_is_added_and_clamped() {
        let glow = glow_with_one_light([20, 30, 40]);
        let mut vertices = [vertex()];
        let colors = [PackedVertex {
            words: [0; 3],
            color: [10, 250, 0, 0],
        }];
        let mut dirty = false;
        glow.apply(&mut vertices, &mut dirty, &colors);
        assert_eq!(vertices[0].color[..3], [30, 255, 40]);
        assert!(dirty);
    }

    #[test]
    fn without_a_light_the_base_colours_come_back_once() {
        let mut glow = glow_with_one_light([20, 30, 40]);
        let mut vertices = [vertex()];
        vertices[0].color = [99, 99, 99, 7];
        let colors = [PackedVertex {
            words: [0; 3],
            color: [1, 2, 3, 0],
        }];
        let mut dirty = true;
        glow = Glow::from_parts(0, 0, *glow.entries(), 0, BUFFER_CAPACITY);
        glow.apply(&mut vertices, &mut dirty, &colors);
        assert_eq!(vertices[0].color, [1, 2, 3, 7]);
        assert!(!dirty);
        vertices[0].color = [5, 5, 5, 5];
        glow.apply(&mut vertices, &mut dirty, &colors);
        assert_eq!(vertices[0].color, [5, 5, 5, 5]);
    }

    #[test]
    fn brighter_lights_come_first() {
        let mut glow = Glow::new();
        glow.limit = 3;
        for brightness in [10, 30, 20] {
            let slot = glow.reserve_entry(brightness).expect("room");
            glow.entries[slot].brightness = brightness;
        }
        let order: Vec<i32> = glow.entries[..3].iter().map(|e| e.brightness).collect();
        assert_eq!(order, vec![30, 20, 10]);
    }
}
