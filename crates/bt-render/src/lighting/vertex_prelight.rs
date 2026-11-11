//! The pre-lighting of a map's vertex colours at map load.
//!
//! Ported from `overlays/db/light.c` (decomp `dd255b2`, overlay `dblight`):
//! `dblight_entrypoint_0` ([`apply_tint`]) and `dblight_entrypoint_1`
//! ([`bake_static_lights`]). Both have one caller, the map set-up of
//! `overlays/gc/mapDll.c`, which runs them for each of the map's two model
//! layers, in this order, before it builds the cell grid of the point lights
//! ([`super::map_point_lights`]).
//!
//! # What the original does
//!
//! Both functions work on the vertices that the map's light section lists
//! ([`LightSection`]) and write the colour bytes of the vertex records
//! (offsets `0xC` to `0xE`).
//!
//! `dblight_entrypoint_0` multiplies the three colour bytes of each listed
//! vertex by the map's tint (`func_800C87DC`, the second map colour of the
//! light list) and shifts the product right by 8, unless the tint is white
//! (255 in every channel).
//!
//! `dblight_entrypoint_1` adds the static point lights to the same vertices.
//! The lights are those of the light list that are in use, lit or just
//! switched off, and whose flags have bit 2 set (`func_800C8760(0, 4)`, then
//! `func_800C878C` for the next ones). For each
//! light within the outer radius of the vertex, the light's colour is scaled
//! by the cosine between the vertex normal and the direction to the light
//! (a vertex with the flag `0x8000` is two-sided and takes the absolute
//! value; any other vertex facing away ignores the light), and then added in
//! full inside the inner radius or with a linear falloff towards the outer
//! one. The sums are clamped to 255 from above.
//!
//! # Rust shape
//!
//! The vertices are a slice of [`N64Vertex`] (the map model's vertex list,
//! `VertexList::vertices_mut`; the original's `func_800B2190(model)` is the
//! address of the first vertex). The light list is a [`LightList`]; its
//! search with a predicate takes the predicate as an argument, and the
//! predicate for index 0 of the build's table (`D_8011A9C0`) is
//! `func_800C8594` ([`PointLight::masked_flags`]).
//!
//! # Equivalence decisions
//!
//! - **The normals.** The original asks the overlay `dbvtxnormal` for the
//!   address of the normal of vertex `n` (`_dbvtxnormal_entrypoint_0`: the
//!   address of the normal section plus `4 * n`) and reads three signed
//!   bytes from it. The port takes a function from the vertex index to the
//!   three bytes (`normals`); the game passes
//!   `|index| VertexNormals::entries()[index]`, signed. The function is called
//!   once for each index of the list, in order, as the original does.
//! - **The model and normals arguments.** `model` (a vertex list) is
//!   replaced by the vertex slice and `normals_id` by `normals`.
//! - **Vertex indices** are `s16` in the file; a negative index or an index
//!   beyond the slice panics where the original reads before or past the
//!   vertex list \[A\]: the map data never holds one.
//! - **The tint's width.** The product of a colour byte and a tint channel
//!   is computed in 32 bits unsigned, then read as signed and shifted
//!   arithmetically, as the original's cast does; a tint above 255 can wrap.
//! - **The scale 0.007874015.** The original multiplies a normal byte by the
//!   single-precision constant 0.007874015 (127 times it is just below 1).
//! - **The colour sum.** Inside the inner radius the light's colour is
//!   added as an integer. In the falloff, `r += scale * colour` is a
//!   single-precision sum of the converted `r` and the product, truncated
//!   to 32 bits (the usual arithmetic conversions). A negative sum (only
//!   from a negative falloff of a light with a wrong inverse range) is
//!   stored as its low byte, as the original's store does.
//!
//! # Findings
//!
//! See `reports/porting/bt_render/lighting.md`, part 4.

use super::light_list::{LightId, LightList, PointLight};
use super::light_section::LightSection;
use bt_assets::model::N64Vertex;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;

/// The flag bit that marks a static point light (the argument of
/// `func_800C8760(0, 4)`).
pub const STATIC_LIGHT_FLAG: i32 = 4;

/// The factor that turns a normal byte into a component (about 1/127).
const NORMAL_SCALE: f32 = 0.007_874_015;

/// The vertex flag that makes a vertex lit from both sides.
const TWO_SIDED: u16 = 0x8000;

/// A tint that leaves the colours alone.
const WHITE: u32 = 255;

fn vertex_slot(index: i16) -> usize {
    usize::try_from(index).unwrap_or_else(|_| panic!("negative vertex index {index}"))
}

/// Multiplies the colour of every listed vertex by the map's tint, unless
/// the tint is white.
///
/// Each channel becomes `(colour * tint) >> 8`, so a tint of 128 halves it.
#[doc(alias = "dblight_entrypoint_0")]
pub fn apply_tint(section: &LightSection, vertices: &mut [N64Vertex], tint: &[u32; 3]) {
    if tint[0] != WHITE || tint[1] != WHITE || tint[2] != WHITE {
        for index in section.vertex_indices() {
            let vertex = &mut vertices[vertex_slot(index)];
            for (channel, &factor) in vertex.color.iter_mut().zip(tint) {
                *channel = (u32::from(*channel).wrapping_mul(factor) as i32 >> 8) as u8;
            }
        }
    }
}

/// Adds the static point lights of the list to the colours of the listed
/// vertices.
///
/// `normals` gives the three signed normal bytes of a vertex by its index.
#[doc(alias = "dblight_entrypoint_1")]
pub fn bake_static_lights(
    section: &LightSection,
    vertices: &mut [N64Vertex],
    normals: &mut impl FnMut(i32) -> [i8; 3],
    lights: &LightList,
) {
    let is_static = |light: &PointLight, mask: i32| light.masked_flags(mask as u32) != 0;
    for index in section.vertex_indices() {
        let normal = normals(i32::from(index));
        let vertex = &mut vertices[vertex_slot(index)];
        let mut sum = [
            i32::from(vertex.color[0]),
            i32::from(vertex.color[1]),
            i32::from(vertex.color[2]),
        ];
        let nx = f32::from(normal[0]) * NORMAL_SCALE;
        let ny = f32::from(normal[1]) * NORMAL_SCALE;
        let nz = f32::from(normal[2]) * NORMAL_SCALE;
        let mut light = lights.find_first(is_static, STATIC_LIGHT_FLAG);
        while light != 0 {
            'light: {
                let id = LightId(light);
                let mut light_pos = Vec3::ZERO;
                lights.position(id, &mut light_pos);
                let mut to_light = [
                    light_pos.x - f32::from(vertex.position[0]),
                    light_pos.y - f32::from(vertex.position[1]),
                    light_pos.z - f32::from(vertex.position[2]),
                ];
                let dist = (to_light[0] * to_light[0]
                    + to_light[1] * to_light[1]
                    + to_light[2] * to_light[2])
                    .sqrt();
                let mut radii = [0.0f32; 3];
                lights.radii_and_inverse_range(id, &mut radii);
                if radii[1] < dist {
                    break 'light;
                }
                let mut rgb = IntRgb::default();
                lights.color_or_black(id, &mut rgb);
                let mut color = [rgb.r, rgb.g, rgb.b];
                if dist != 0.0 {
                    let scale = 1.0 / dist;
                    to_light[0] *= scale;
                    to_light[1] *= scale;
                    to_light[2] *= scale;
                    let mut n_dot_l = to_light[0] * nx + to_light[1] * ny + to_light[2] * nz;
                    if n_dot_l < 0.0 {
                        if vertex.flags & TWO_SIDED == 0 {
                            break 'light;
                        }
                        n_dot_l = -n_dot_l;
                    }
                    for channel in &mut color {
                        *channel = truncate_to_i32(*channel as f32 * n_dot_l);
                    }
                }
                if dist <= radii[0] {
                    for (total, add) in sum.iter_mut().zip(color) {
                        *total = total.wrapping_add(add);
                    }
                } else {
                    let scale = 1.0 - ((dist - radii[0]) * radii[2]);
                    for (total, add) in sum.iter_mut().zip(color) {
                        *total = truncate_to_i32(*total as f32 + scale * add as f32);
                    }
                }
            }
            light = lights.find_next(light, is_static, STATIC_LIGHT_FLAG);
        }
        for (channel, total) in vertex.color.iter_mut().zip(sum) {
            *channel = if total >= 0x100 { 0xFF } else { total as u8 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section_bytes(indices: &[i16]) -> Vec<u8> {
        let mut bytes = vec![0u8; 0x18];
        bytes[0x14..0x18].copy_from_slice(&(indices.len() as i32).to_be_bytes());
        for index in indices {
            bytes.extend_from_slice(&index.to_be_bytes());
        }
        bytes
    }

    fn vertex(color: [u8; 3]) -> N64Vertex {
        N64Vertex {
            position: [0; 3],
            flags: 0,
            texture: [0; 2],
            color: [color[0], color[1], color[2], 77],
        }
    }

    #[test]
    fn tint_scales_the_listed_vertices_only() {
        let bytes = section_bytes(&[1]);
        let section = LightSection::new(&bytes).unwrap();
        let mut vertices = [vertex([200, 100, 50]), vertex([200, 100, 50])];
        apply_tint(&section, &mut vertices, &[128, 255, 0]);
        assert_eq!(vertices[0].color, [200, 100, 50, 77]);
        assert_eq!(vertices[1].color, [100, 99, 0, 77]);
    }

    #[test]
    fn a_white_tint_changes_nothing() {
        let bytes = section_bytes(&[0]);
        let section = LightSection::new(&bytes).unwrap();
        let mut vertices = [vertex([200, 100, 50])];
        apply_tint(&section, &mut vertices, &[255, 255, 255]);
        assert_eq!(vertices[0].color, [200, 100, 50, 77]);
    }

    #[test]
    fn a_static_light_adds_its_colour_with_the_falloff() {
        use super::super::light_list::PointLight;
        use bt_core::math::color::Rgb8;
        use bt_core::math::vec3::ShortVec3;
        let bytes = section_bytes(&[0]);
        let section = LightSection::new(&bytes).unwrap();
        let mut vertices = [vertex([10, 10, 10])];
        let light = PointLight {
            position: ShortVec3 { x: 0, y: 10, z: 0 },
            inner_radius: 5,
            outer_radius: 20,
            color: Rgb8 {
                r: 100,
                g: 200,
                b: 0,
            },
            inverse_range: 1.0 / 15.0,
            claimed: 1,
            flags: 4,
            changed: 0,
            lit: 1,
            switched_off: 0,
            moved: 0,
        };
        let lights = LightList::from_parts(
            vec![light],
            Default::default(),
            Default::default(),
            Default::default(),
            Vec3::ZERO,
        );
        // The normal points at the light; a normal facing away is not lit.
        bake_static_lights(&section, &mut vertices, &mut |_| [0, 127, 0], &lights);
        let lit = vertices[0].color;
        assert!(lit[0] > 10 && lit[1] > 10 && lit[2] == 10, "{lit:?}");
        let mut away = [vertex([10, 10, 10])];
        bake_static_lights(&section, &mut away, &mut |_| [0, -127, 0], &lights);
        assert_eq!(away[0].color, [10, 10, 10, 77]);
        // A two-sided vertex takes the light from behind too.
        away[0].flags = 0x8000;
        bake_static_lights(&section, &mut away, &mut |_| [0, -127, 0], &lights);
        assert_eq!(away[0].color, lit);
    }

    #[test]
    fn without_lights_the_colours_stay() {
        let bytes = section_bytes(&[0]);
        let section = LightSection::new(&bytes).unwrap();
        let mut vertices = [vertex([200, 100, 50])];
        let lights = LightList::new();
        bake_static_lights(&section, &mut vertices, &mut |_| [0, 127, 0], &lights);
        assert_eq!(vertices[0].color, [200, 100, 50, 77]);
    }
}
