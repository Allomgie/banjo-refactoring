//! `world::mesh_fx::vp::light` (TU `overlays/vp/light.c`): the light grid of a layer, which adds the colour of the map's
//! point lights to the vertices of the groups that lie in the cells their outer radius reaches, and bakes the static
//! lights into the layer when it is made.
//!
//! | Original | Rust |
//! |---|---|
//! | `vplight_entrypoint_0` | [`new_light`] |
//! | `vplight_entrypoint_1` | [`release_vertex_effect`](super::release_vertex_effect) |
//! | `func_80800134_vplight` | [`cell_range`] |
//! | `vplight_entrypoint_2` | [`update_light`] |
//! | `func_808004B0_vplight`, `func_80800518_vplight` | the private `light_position`, `light_radii` |
//! | `vplight_entrypoint_3` | [`apply_light`] |
//! | `vplight_entrypoint_4` | [`bake_light`] |
//!
//! # Equivalence decisions
//!
//! - **A light's id is stored as its low byte** in a group's 14 slots (0 is a free slot, and no light has the id 0: the
//!   ids start at 1). A light with an id above 255 is found by no group (the original compares the byte with the
//!   whole id) but is stored with its low byte.
//! - **The count byte wraps** (`wrapping_add`, `wrapping_sub`); a group holds 14 lights at most, the 15th is not added.
//! - **A moved light is first dropped from the groups that hold it, then added to the groups of its cells**; the walk
//!   is over the groups in index order and over the lights in the list's order.
//! - **The fixed point is the shared one** ([`FixedRadii`]): the falloff of a vertex is
//!   [`FixedRadii::additive_weight`], whose steps are the original's (the squared distance in 32 bits, the root of it
//!   times 256 truncated, the term times 4).
//! - **The cell table holds `Option<i16>`**: the original's -1 is the one "none" and is tested as `>= 0`.

use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;
use bt_render::lighting::falloff::{
    FixedRadii, INVERSE_RANGE_SCALE, RADIUS_SCALE, squared_distance,
};
use bt_render::lighting::light_list::{Change, LightFlags, LightId, LightList, PointLight};

use super::{GROUP_OUTSIDE_SECTION, VertexEffectRecord, VertexEffectSection};

/// How many lights a group holds.
pub const GROUP_CAPACITY: usize = 14;

/// A cell index beyond the grid's cell table.
pub const CELL_OUTSIDE: &str = "vertex light: a cell index is beyond the grid's cell table";
/// A cell that names a group the grid does not have.
pub const CELL_GROUP_OUTSIDE: &str = "vertex light: a cell names a group beyond the grid's groups";
/// A group whose cell is not in the grid.
pub const GROUP_CELL_OUTSIDE: &str = "vertex light: a group's cell is not in the grid";

/// The lights of one group: whether the record keys it, how many lights it holds and their ids.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LightGroup {
    /// Whether the record keys the group (the original's byte is 0 or 1).
    pub used: bool,
    /// The number of lights.
    pub light_count: u8,
    /// The low bytes of the lights' ids; 0 for a free slot.
    pub lights: [u8; GROUP_CAPACITY],
}

/// The state of a light grid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VertexLight {
    /// One per group of the section.
    pub groups: Vec<LightGroup>,
    /// The group of each cell of the grid; `None` for a cell no group lies in.
    pub cell_groups: Vec<Option<i16>>,
}

/// The light grid of a record: the groups it keys, and the cell each of them lies in.
///
/// # Panics
///
/// If a keyed group's cell is not in the grid ([`GROUP_CELL_OUTSIDE`]; the original writes beside its table), or the
/// record has no key table for a group.
#[doc(alias = "vplight_entrypoint_0")]
pub fn new_light(section: &VertexEffectSection, record: &VertexEffectRecord) -> VertexLight {
    let mut light = VertexLight {
        groups: vec![LightGroup::default(); section.groups.len()],
        cell_groups: vec![None; usize::from(section.cell_count)],
    };
    for (index, group) in section.groups.iter().enumerate() {
        let keys = record
            .group_keys
            .get(index)
            .unwrap_or_else(|| panic!("{}", super::GROUP_KEYS_OUTSIDE));
        if keys.count != 0 {
            light.groups[index].used = true;
            let cell =
                usize::try_from(group.cell).unwrap_or_else(|_| panic!("{GROUP_CELL_OUTSIDE}"));
            *light
                .cell_groups
                .get_mut(cell)
                .unwrap_or_else(|| panic!("{GROUP_CELL_OUTSIDE}")) = Some(index as i16);
        }
    }
    light
}

/// The range of cells a sphere reaches, per axis: the cell of each end of the sphere, truncated (one lower below zero)
/// and clamped to the grid, relative to the grid's lowest cell.
///
/// # Panics
///
/// Where the console stops at a float conversion ([`truncate_to_i32`]).
#[doc(alias = "func_80800134_vplight")]
pub fn cell_range(
    section: &VertexEffectSection,
    center: &[f32; 3],
    radius: f32,
) -> ([i32; 3], [i32; 3]) {
    let mut low_cell = [0; 3];
    let mut high_cell = [0; 3];
    for axis in 0..3 {
        let low_position = center[axis] - radius;
        let high_position = center[axis] + radius;
        let mut low = truncate_to_i32(section.grid_scale * low_position);
        let mut high = truncate_to_i32(section.grid_scale * high_position);
        if low_position < 0.0 {
            low = low.wrapping_sub(1);
        }
        if high_position < 0.0 {
            high = high.wrapping_sub(1);
        }
        let grid_low = i32::from(section.grid_low[axis]);
        let grid_high = i32::from(section.grid_high[axis]);
        low = low.max(grid_low).min(grid_high);
        high = high.max(grid_low).min(grid_high);
        low_cell[axis] = low - grid_low;
        high_cell[axis] = high - grid_low;
    }
    (low_cell, high_cell)
}

/// The position of a light in whole units.
///
/// # Panics
///
/// Where the console stops at a float conversion ([`truncate_to_i32`]).
#[doc(alias = "func_808004B0_vplight")]
fn light_position(lights: &LightList, id: LightId) -> [i32; 3] {
    let position = lights.position(id);
    [
        truncate_to_i32(position.x),
        truncate_to_i32(position.y),
        truncate_to_i32(position.z),
    ]
}

/// The radii of a light in the fixed point of the shading: the inner radius times 256, the outer radius squared and the
/// inverse range times 16384.
///
/// # Panics
///
/// Where the console stops at a float conversion ([`truncate_to_i32`]).
#[doc(alias = "func_80800518_vplight")]
fn light_radii(lights: &LightList, id: LightId) -> FixedRadii {
    let (radii, inverse_range) = lights.radii_and_inverse_range(id);
    FixedRadii {
        inner: truncate_to_i32(radii[0] * RADIUS_SCALE),
        radius_squared: truncate_to_i32(radii[1] * radii[1]),
        falloff: truncate_to_i32(inverse_range * INVERSE_RANGE_SCALE),
    }
}

/// Re-bins the lights that changed this frame: each is dropped from the groups that hold it (marking them dirty) and,
/// if it moved, added to a free slot of the groups of the cells its outer sphere reaches (marking them dirty).
///
/// # Panics
///
/// If a cell is beyond the grid ([`CELL_OUTSIDE`], [`CELL_GROUP_OUTSIDE`]); at a float conversion where the console
/// stops.
#[doc(alias = "vplight_entrypoint_2")]
pub fn update_light(
    lights: &LightList,
    light: &mut VertexLight,
    section: &mut VertexEffectSection,
) {
    let is_updated = |light: &PointLight| {
        light.changed != Change::Unchanged && light.flags.intersects(LightFlags::MAP)
    };
    for id in lights.matching(is_updated) {
        let moved = lights.moved(id);
        for (index, group) in light.groups.iter_mut().enumerate() {
            if !group.used || group.light_count == 0 {
                continue;
            }
            if let Some(slot) = group
                .lights
                .iter()
                .position(|&held| i32::from(held) == id.0)
            {
                if moved {
                    group.lights[slot] = 0;
                    group.light_count = group.light_count.wrapping_sub(1);
                }
                section
                    .groups
                    .get_mut(index)
                    .unwrap_or_else(|| panic!("{GROUP_OUTSIDE_SECTION}"))
                    .dirty = 1;
            }
        }
        if !moved {
            continue;
        }
        let position = lights.position(id);
        let (low, high) = cell_range(
            section,
            &[position.x, position.y, position.z],
            lights.radii(id)[1],
        );
        for z in low[2]..=high[2] {
            for y in low[1]..=high[1] {
                for x in low[0]..=high[0] {
                    let cell = i32::from(section.grid_plane)
                        .wrapping_mul(z)
                        .wrapping_add(x)
                        .wrapping_add(y.wrapping_mul(i32::from(section.grid_width)));
                    let group_index = usize::try_from(cell)
                        .ok()
                        .and_then(|cell| light.cell_groups.get(cell))
                        .unwrap_or_else(|| panic!("{CELL_OUTSIDE}"));
                    let Some(group_index) = *group_index else {
                        continue;
                    };
                    let target = light
                        .groups
                        .get_mut(group_index as usize)
                        .unwrap_or_else(|| panic!("{CELL_GROUP_OUTSIDE}"));
                    if !target.used {
                        continue;
                    }
                    if let Some(slot) = target.lights.iter().position(|&held| held == 0) {
                        target.lights[slot] = id.0 as u8;
                        target.light_count = target.light_count.wrapping_add(1);
                        section
                            .groups
                            .get_mut(group_index as usize)
                            .unwrap_or_else(|| panic!("{GROUP_OUTSIDE_SECTION}"))
                            .dirty = 1;
                    }
                }
            }
        }
    }
}

/// Adds the colour of every light the group holds to the colours of the vertices, with the falloff between the inner
/// and the outer radius, each channel clamped to 255.
///
/// # Panics
///
/// If the group is not in the grid ([`GROUP_OUTSIDE_SECTION`]); at a float conversion where the console stops.
#[doc(alias = "vplight_entrypoint_3")]
pub fn apply_light(
    lights: &LightList,
    light: &VertexLight,
    group: usize,
    vertices: &mut [N64Vertex],
) {
    let group = light
        .groups
        .get(group)
        .unwrap_or_else(|| panic!("{GROUP_OUTSIDE_SECTION}"));
    if group.light_count == 0 {
        return;
    }
    for &held in group.lights.iter().filter(|&&held| held != 0) {
        let id = LightId(i32::from(held));
        let position = light_position(lights, id);
        let radii = light_radii(lights, id);
        let color: [i32; 3] = lights.color_or_black(id).into();
        for vertex in vertices.iter_mut() {
            let squared = squared_distance(&position, &vertex.position);
            let Some(weight) = radii.additive_weight(squared) else {
                continue;
            };
            for (channel, add) in vertex.color.iter_mut().zip(color) {
                let sum = i32::from(*channel).wrapping_add(add.wrapping_mul(weight) >> 16);
                *channel = if sum >= 256 { 255 } else { sum as u8 };
            }
        }
    }
}

/// Bakes the static lights into the colours of the vertices: for each vertex the colours of all the lights that reach
/// it are added to its own, then each channel is clamped to 255.
///
/// # Panics
///
/// At a float conversion where the console stops.
#[doc(alias = "vplight_entrypoint_4")]
pub fn bake_light(lights: &LightList, vertices: &mut [N64Vertex]) {
    for vertex in vertices {
        let mut sum = [
            i32::from(vertex.color[0]),
            i32::from(vertex.color[1]),
            i32::from(vertex.color[2]),
        ];
        for id in lights.matching(|light| light.flags.intersects(LightFlags::STATIC)) {
            let position = light_position(lights, id);
            let radii = light_radii(lights, id);
            let color: [i32; 3] = lights.color_or_black(id).into();
            let squared = squared_distance(&position, &vertex.position);
            let Some(weight) = radii.additive_weight(squared) else {
                continue;
            };
            for (total, add) in sum.iter_mut().zip(color) {
                *total = total.wrapping_add(add.wrapping_mul(weight) >> 16);
            }
        }
        for (channel, total) in vertex.color.iter_mut().zip(sum) {
            *channel = if total >= 256 { 255 } else { total as u8 };
        }
    }
}
