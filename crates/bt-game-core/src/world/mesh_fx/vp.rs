//! `world::mesh_fx::vp` (TU `overlays/vp/module.c`): the vertex effects of a map layer, the second plug-in family
//! next to the mesh effects of the registry.
//!
//! A layer's model may carry a vertex-effect section ([`VertexEffectSection`]): records that name an effect (a grid of
//! lights, a flicker, a glow, a texture scroll, a wibble) and the runs of vertices each touches, grouped by the
//! section's vertex groups. The module keeps one entry per record ([`VertexEffects`]), a copy of the layer's vertices
//! (`base_vertices`, filled by [`copy_vertices_to_map`], with the static
//! lights baked in), runs every enabled entry's update per frame (which marks groups dirty), and at draw time rebuilds
//! each dirty group in view from the copy through every entry and scatters it into the layer's vertices. No model of the
//! ROM has a vertex-effect section: the family is dead in play, the port keeps it whole and the oracle is its only
//! check.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_vpmodule` | [`kind_of_id`] |
//! | `vpmodule_entrypoint_0` | [`new_vertex_effects`] with the private `bake` (`func_808005C4_vpmodule`) |
//! | `vpmodule_entrypoint_1` | [`free_vertex_effects`] |
//! | `vpmodule_entrypoint_2` | [`update_vertex_effects`] |
//! | `vpmodule_entrypoint_3` | [`apply_vertex_effects`] |
//! | `vpmodule_entrypoint_4` | [`set_vertex_effect_enabled`] |
//! | `vplight_entrypoint_1`, `vpflicker_entrypoint_1`, `vpglow_entrypoint_1`, `vpscroll_entrypoint_1`, `vpwibble_entrypoint_1` | [`release_vertex_effect`] |
//!
//! The kinds' hooks (the table `D_808008C0_vpmodule`: create, update, release, apply and an optional init per kind) are
//! `match`es over [`VertexEffectData`]. No caller in the game reaches the functions of the kinds but through this
//! table (decomp dd255b2).
//!
//! # Equivalence decisions
//!
//! - **The section is typed.** The original reads the section's bytes with offsets; the port keeps them as records
//!   ([`VertexEffectSection`] and its parts, the form `bt_assets` is to parse them into, Q-4dL6-9). The adapter builds
//!   them from the oracle's bytes.
//! - **The block is a struct.** The heap block of the original (entries, base copy, work copy) is [`VertexEffects`]:
//!   the base copy has `vertex_count` vertices and the work copy `work_vertex_count`. The work copy is scratch by use
//!   (a group is copied into it at the start of each group's step), and it is part of the state the adapter compares
//!   (Q-4dL6-10).
//! - **The scatter's destination is the vertex's tag** (the low 15 bits of its flag word), not its position in the
//!   group.
//! - **Every entry's apply runs for each run of a group, enabled or not**; only the update tests the switch.
//! - **The light list is read through `&LightList`** (the sister port `bt_render::lighting::map_point_lights` does the
//!   same) and the falloff is [`FixedRadii::additive_weight`](bt_render::lighting::falloff::FixedRadii::additive_weight),
//!   which the glow and the grid share.
//! - **Services** the effects need but do not own are the narrow trait [`VertexEffectsWorld`] (the light list, the
//!   frame time, the secondary random stream and the visibility of a box) and [`WibbleTables`].
//!
//! # Where the original reads beside its data
//!
//! The port stops with a message where the original's access leaves the block it works on (a vertex count above the
//! work copy or none at all, a run beyond the layer's vertices, a key area that ends too soon, a record id outside every
//! range). Each
//! is a glitch candidate (DEVIATIONS rows in the report); none is reachable with the assets of the ROM.

use bt_assets::model::vpl::copy_vertices_to_map;
use bt_assets::model::{N64Vertex, VertexList};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::ShortVec3;
use bt_render::lighting::light_list::LightList;

pub mod flicker;
pub mod glow;
pub mod light;
pub mod scroll;
pub mod wibble;

use flicker::VertexFlicker;
use glow::VertexGlow;
use light::VertexLight;
use scroll::VertexScroll;
use wibble::{VertexWibble, WibbleTables};

/// The mask of a vertex's flag word that holds the tag (the vertex's slot in the layer).
const TAG_MASK: u16 = 0x7FFF;

/// A record id outside every kind's range (the original indexes its table with -1).
pub const RECORD_ID_OUTSIDE: &str = "vertex effects: record id outside every kind's range";
/// A section whose vertex count is negative (the original sizes its block by it).
pub const VERTEX_COUNT_NEGATIVE: &str = "vertex effects: the section's vertex count is negative";
/// A group that names vertices outside the base copy.
pub const GROUP_OUTSIDE_BASE: &str = "vertex effects: a group names vertices outside the base copy";
/// A group with more vertices than the work copy holds.
pub const GROUP_OUTSIDE_WORK: &str = "vertex effects: a group has more vertices than the work copy";
/// A group without vertices: the original's copy of zero bytes (`aligned8_memcpy` tests after its first step) runs on
/// until the address error.
pub const GROUP_EMPTY: &str =
    "vertex effects: a group without vertices (the original's copy of zero bytes runs on)";
/// A run reaches beyond the work copy.
pub const RUN_OUTSIDE_WORK: &str = "vertex effects: a run of vertices reaches beyond the work copy";
/// A key area that ends before the run the group's key count names.
pub const KEYS_OUTSIDE: &str = "vertex effects: a record's key area ends inside a run";
/// A group without a key table in a record.
pub const GROUP_KEYS_OUTSIDE: &str = "vertex effects: a record has no key table for a group";
/// An entry whose record is not in the section.
pub const RECORD_OUTSIDE: &str = "vertex effects: an entry names a record outside the section";
/// A vertex whose tag is beyond the layer's vertices.
pub const SCATTER_OUTSIDE: &str = "vertex effects: a vertex's tag is beyond the layer's vertices";
/// A group index beyond the section's groups.
pub const GROUP_OUTSIDE_SECTION: &str =
    "vertex effects: a group index is beyond the section's groups";

/// The runs of vertices a record keys for one group: the offset of its keys in the record's key area, and how many
/// bytes of keys (two per run).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertexGroupKeys {
    /// The offset of the group's keys in [`VertexEffectRecord::keys`].
    pub offset: u16,
    /// The number of key bytes; 0 for a group the record does not touch.
    pub count: u16,
}

/// One vertex group of the section (a record of 0x14 bytes in the original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertexGroupRecord {
    /// The group's first vertex in the base copy.
    pub first_vertex: i16,
    /// The number of vertices.
    pub vertex_count: u8,
    /// Nonzero while the group has to be rebuilt; the draw tests it as a word, the effects store 1.
    pub dirty: u8,
    /// The corners of the group's box, for the visibility test.
    pub low: ShortVec3,
    /// See `low`.
    pub high: ShortVec3,
    /// The grid cell the group lies in (used by the light grid).
    pub cell: i32,
}

/// One record of the section: an effect and what it touches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VertexEffectRecord {
    /// The effect's id; its range gives the kind ([`kind_of_id`]).
    pub id: i32,
    /// The bounds the wibble reads.
    pub low: ShortVec3,
    /// See `low`.
    pub high: ShortVec3,
    /// One entry per group of the section.
    pub group_keys: Vec<VertexGroupKeys>,
    /// The key area after the table of group keys: per run the number of vertices and the first one.
    pub keys: Vec<u8>,
}

/// The vertex-effect section of a layer's model. Provisional form of what `bt_assets` is to parse (Q-4dL6-9).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VertexEffectSection {
    /// The grid's lowest cell (the light grid).
    pub grid_low: [i16; 3],
    /// The grid's highest cell.
    pub grid_high: [i16; 3],
    /// The cells of a row.
    pub grid_width: u16,
    /// The cells of a plane.
    pub grid_plane: u16,
    /// The number of cells.
    pub cell_count: u16,
    /// The factor from a position to a cell.
    pub grid_scale: f32,
    /// The vertices of the layer's base copy.
    pub vertex_count: i16,
    /// The vertices of the work copy.
    pub work_vertex_count: i16,
    /// The vertex groups.
    pub groups: Vec<VertexGroupRecord>,
    /// The records.
    pub records: Vec<VertexEffectRecord>,
}

/// The kind of an effect (the index into the table of hooks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertexEffectKind {
    /// The light grid.
    Light,
    /// The radial ripple.
    Wibble,
    /// The random brightness.
    Flicker,
    /// The pulsing brightness.
    Glow,
    /// The texture scroll.
    Scroll,
}

/// The state of one entry, by kind.
#[derive(Clone, Debug, PartialEq)]
pub enum VertexEffectData {
    /// See [`VertexLight`].
    Light(VertexLight),
    /// See [`VertexWibble`].
    Wibble(VertexWibble),
    /// See [`VertexFlicker`].
    Flicker(VertexFlicker),
    /// See [`VertexGlow`].
    Glow(VertexGlow),
    /// See [`VertexScroll`].
    Scroll(VertexScroll),
}

/// One entry of the module (8 bytes in the original).
#[derive(Clone, Debug, PartialEq)]
pub struct VertexEffect {
    /// The switch; the update tests it as a word, the setter stores the low byte of its argument.
    pub enabled: u8,
    /// The index of the entry's record in the section.
    pub record: u16,
    /// The state.
    pub data: VertexEffectData,
}

/// The vertex effects of a layer: the entries and the two copies of the vertices (the heap block of the original).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VertexEffects {
    /// One entry per record.
    pub entries: Vec<VertexEffect>,
    /// The layer's vertices as the tinted copy left them, by their stored index.
    pub base_vertices: Vec<N64Vertex>,
    /// The copy a group is rebuilt in.
    pub work: Vec<N64Vertex>,
}

/// What the vertex effects need from the engine, besides the light list's data.
pub trait VertexEffectsWorld: WibbleTables {
    /// The light list (`D_8012AB00`).
    fn lights(&self) -> &LightList;
    /// The time step of the frame (`func_800D8FF8`).
    fn frame_time(&self) -> f32;
    /// A float between `low` and `high` from the secondary random stream (`func_800DC264`).
    fn secondary_float_in(&mut self, low: f32, high: f32) -> f32;
    /// Whether the box with these corners is in view (`func_800E3DC0`).
    fn box_is_visible(&mut self, low: &ShortVec3, high: &ShortVec3) -> bool;
}

/// A vertex with every field zero (what the original's block holds where nothing was written, on the oracle's
/// zeroed heap).
const ZERO_VERTEX: N64Vertex = N64Vertex {
    position: [0; 3],
    flags: 0,
    texture: [0; 2],
    color: [0; 4],
};

/// The kind of an effect id, or `None` where the original answers -1.
#[doc(alias = "func_80800000_vpmodule")]
pub fn kind_of_id(id: i32) -> Option<VertexEffectKind> {
    if id == 0 {
        return Some(VertexEffectKind::Light);
    }
    if (0x4B0..0x6A4).contains(&id) || (0x834..0x898).contains(&id) {
        return Some(VertexEffectKind::Wibble);
    }
    if (0xC8..0x12C).contains(&id) {
        return Some(VertexEffectKind::Flicker);
    }
    if (0x1F4..0x258).contains(&id) {
        return Some(VertexEffectKind::Glow);
    }
    if (0x64..0xC8).contains(&id) {
        return Some(VertexEffectKind::Scroll);
    }
    None
}

/// A float stored into an `i16`: converted to a 32-bit integer first ([`truncate_to_i32`], which stops where the
/// console does), then narrowed to the low 16 bits.
pub(crate) fn truncate_to_i16(value: f32) -> i16 {
    truncate_to_i32(value) as i16
}

/// A float stored into a byte: converted to a 32-bit integer first ([`truncate_to_i32`]), then narrowed to the low
/// 8 bits.
fn truncate_to_u8(value: f32) -> u8 {
    truncate_to_i32(value) as u8
}

/// The indices of the groups a record touches: the groups whose key count is nonzero, in order (the part of the four
/// creates that the flicker, glow, scroll and wibble share).
pub(crate) fn keyed_groups(record: &VertexEffectRecord, group_count: usize) -> Vec<i16> {
    let mut groups = Vec::new();
    for (index, keys) in record.group_keys.iter().take(group_count).enumerate() {
        if keys.count != 0 {
            groups.push(index as i16);
        }
    }
    groups
}

/// Marks the given groups dirty (the part of the four updates that they share).
pub(crate) fn mark_dirty(section: &mut VertexEffectSection, groups: &[i16]) {
    for &group in groups {
        section
            .groups
            .get_mut(group as usize)
            .unwrap_or_else(|| panic!("{GROUP_OUTSIDE_SECTION}"))
            .dirty = 1;
    }
}

/// The runs a record keys for a group: per run the number of vertices and the first one.
fn runs(record: &VertexEffectRecord, group: usize) -> impl Iterator<Item = (u8, u8)> + '_ {
    let keys = *record
        .group_keys
        .get(group)
        .unwrap_or_else(|| panic!("{GROUP_KEYS_OUTSIDE}"));
    let start = usize::from(keys.offset);
    let key = move |at: usize| {
        *record
            .keys
            .get(at)
            .unwrap_or_else(|| panic!("{KEYS_OUTSIDE}"))
    };
    (start..start + usize::from(keys.count))
        .step_by(2)
        .map(move |at| (key(at), key(at + 1)))
}

/// The record of an entry.
fn record_of<'a>(section: &'a VertexEffectSection, entry: &VertexEffect) -> &'a VertexEffectRecord {
    section
        .records
        .get(usize::from(entry.record))
        .unwrap_or_else(|| panic!("{RECORD_OUTSIDE}"))
}

/// Copies a group's vertices from the base copy into the work copy and returns how many there are.
fn load_group(base: &[N64Vertex], work: &mut [N64Vertex], group: &VertexGroupRecord) -> usize {
    let count = usize::from(group.vertex_count);
    assert!(count != 0, "{GROUP_EMPTY}");
    let first =
        usize::try_from(group.first_vertex).unwrap_or_else(|_| panic!("{GROUP_OUTSIDE_BASE}"));
    let source = base
        .get(first..first + count)
        .unwrap_or_else(|| panic!("{GROUP_OUTSIDE_BASE}"));
    work.get_mut(..count)
        .unwrap_or_else(|| panic!("{GROUP_OUTSIDE_WORK}"))
        .copy_from_slice(source);
    count
}

/// Puts the first `count` vertices of the work copy into the layer's vertices, each at the slot its tag names.
fn scatter(work: &[N64Vertex], count: usize, layer: &mut VertexList) {
    let destination = layer.vertices_mut();
    for vertex in &work[..count] {
        let tag = usize::from(vertex.flags & TAG_MASK);
        *destination
            .get_mut(tag)
            .unwrap_or_else(|| panic!("{SCATTER_OUTSIDE}")) = *vertex;
    }
}

/// The effects of a layer: one entry per record of its section, the tinted copy of the layer's vertices, and the
/// static lights baked into the layer. `None` for a section without records.
///
/// # Panics
///
/// Where the original reads beside its data: a record id outside every range ([`RECORD_ID_OUTSIDE`]), and what
/// [`new_light`](light::new_light) and the other creates stop at.
#[doc(alias = "vpmodule_entrypoint_0")]
pub fn new_vertex_effects<W: VertexEffectsWorld>(
    world: &W,
    section: &VertexEffectSection,
    layer: &mut VertexList,
    tint: [i32; 3],
) -> Option<Box<VertexEffects>> {
    if section.records.is_empty() {
        return None;
    }
    let mut entries = Vec::with_capacity(section.records.len());
    for (index, record) in section.records.iter().enumerate() {
        let kind = kind_of_id(record.id).unwrap_or_else(|| panic!("{RECORD_ID_OUTSIDE}"));
        let data = match kind {
            VertexEffectKind::Light => VertexEffectData::Light(light::new_light(section, record)),
            VertexEffectKind::Wibble => VertexEffectData::Wibble(wibble::new_wibble(
                section,
                record,
                &world.wibble_preset(record.id),
            )),
            VertexEffectKind::Flicker => {
                VertexEffectData::Flicker(flicker::new_flicker(section, record))
            }
            VertexEffectKind::Glow => VertexEffectData::Glow(glow::new_glow(section, record)),
            VertexEffectKind::Scroll => {
                VertexEffectData::Scroll(scroll::new_scroll(section, record))
            }
        };
        entries.push(VertexEffect {
            enabled: 1,
            record: index as u16,
            data,
        });
    }
    let count =
        |value: i16| usize::try_from(value).unwrap_or_else(|_| panic!("{VERTEX_COUNT_NEGATIVE}"));
    let mut effects = Box::new(VertexEffects {
        entries,
        base_vertices: vec![ZERO_VERTEX; count(section.vertex_count)],
        work: vec![ZERO_VERTEX; count(section.work_vertex_count)],
    });
    copy_vertices_to_map(layer, &mut effects.base_vertices, tint);
    bake(world, &mut effects, section, layer);
    Some(effects)
}

/// Runs each entry's optional init (the light's bake of the static lights) over the runs of every group, then puts the
/// group back into the base copy and scatters it into the layer.
#[doc(alias = "func_808005C4_vpmodule")]
fn bake<W: VertexEffectsWorld>(
    world: &W,
    effects: &mut VertexEffects,
    section: &VertexEffectSection,
    layer: &mut VertexList,
) {
    let VertexEffects {
        entries,
        base_vertices,
        work,
    } = effects;
    for (index, group) in section.groups.iter().enumerate() {
        let count = load_group(base_vertices, work, group);
        for entry in entries.iter() {
            if !matches!(entry.data, VertexEffectData::Light(_)) {
                continue;
            }
            for (run, first) in runs(record_of(section, entry), index) {
                let (run, first) = (usize::from(run), usize::from(first));
                let vertices = work
                    .get_mut(first..first + run)
                    .unwrap_or_else(|| panic!("{RUN_OUTSIDE_WORK}"));
                light::bake_light(world.lights(), vertices);
            }
        }
        let first = group.first_vertex as usize;
        base_vertices[first..first + count].copy_from_slice(&work[..count]);
        scatter(work, count, layer);
    }
}

/// Releases the effects of a layer: every entry's state, then the block.
#[doc(alias = "vpmodule_entrypoint_1")]
pub fn free_vertex_effects(effects: VertexEffects) {
    for entry in effects.entries {
        release_vertex_effect(entry.data);
    }
}

/// Releases one entry's state (the heap free every kind's release hook is).
#[doc(alias = "vplight_entrypoint_1")]
#[doc(alias = "vpflicker_entrypoint_1")]
#[doc(alias = "vpglow_entrypoint_1")]
#[doc(alias = "vpscroll_entrypoint_1")]
#[doc(alias = "vpwibble_entrypoint_1")]
pub fn release_vertex_effect(data: VertexEffectData) {
    drop(data);
}

/// Runs the update of every enabled entry.
#[doc(alias = "vpmodule_entrypoint_2")]
pub fn update_vertex_effects<W: VertexEffectsWorld>(
    world: &mut W,
    effects: &mut VertexEffects,
    section: &mut VertexEffectSection,
) {
    for entry in &mut effects.entries {
        if entry.enabled == 0 {
            continue;
        }
        match &mut entry.data {
            VertexEffectData::Light(state) => light::update_light(world.lights(), state, section),
            VertexEffectData::Wibble(state) => {
                wibble::update_wibble(world.frame_time(), state, section)
            }
            VertexEffectData::Flicker(state) => flicker::update_flicker(world, state, section),
            VertexEffectData::Glow(state) => glow::update_glow(world.frame_time(), state, section),
            VertexEffectData::Scroll(state) => {
                scroll::update_scroll(world.frame_time(), state, section)
            }
        }
    }
}

/// The draw step: rebuilds every dirty group in view from the base copy through all entries (enabled or not) and
/// scatters it into the layer.
#[doc(alias = "vpmodule_entrypoint_3")]
pub fn apply_vertex_effects<W: VertexEffectsWorld>(
    world: &mut W,
    effects: &mut VertexEffects,
    section: &mut VertexEffectSection,
    layer: &mut VertexList,
) {
    let VertexEffects {
        entries,
        base_vertices,
        work,
    } = effects;
    let VertexEffectSection {
        groups, records, ..
    } = section;
    for (index, group) in groups.iter_mut().enumerate() {
        if group.dirty == 0 {
            continue;
        }
        if !world.box_is_visible(&group.low, &group.high) {
            continue;
        }
        let count = load_group(base_vertices, work, group);
        for entry in entries.iter() {
            let record = records
                .get(usize::from(entry.record))
                .unwrap_or_else(|| panic!("{RECORD_OUTSIDE}"));
            for (run, first) in runs(record, index) {
                let (run, first) = (usize::from(run), usize::from(first));
                let vertices = work
                    .get_mut(first..first + run)
                    .unwrap_or_else(|| panic!("{RUN_OUTSIDE_WORK}"));
                match &entry.data {
                    VertexEffectData::Light(state) => {
                        light::apply_light(world.lights(), state, index, vertices)
                    }
                    VertexEffectData::Wibble(state) => {
                        wibble::apply_wibble(&*world, state, vertices)
                    }
                    VertexEffectData::Flicker(state) => {
                        scale_colors_in_place(state.factor, vertices)
                    }
                    VertexEffectData::Glow(state) => scale_colors_in_place(state.value, vertices),
                    VertexEffectData::Scroll(state) => {
                        scroll::scroll_in_place(state.offset, vertices)
                    }
                }
            }
        }
        scatter(work, count, layer);
        group.dirty = 0;
    }
}

/// Multiplies the colour channels (red, green and blue) of the vertices by `level`, each truncated to a byte.
///
/// # Panics
///
/// Where the console stops at the float conversion ([`truncate_to_i32`]): a `level` that is NaN or too large.
#[doc(alias = "vpflicker_entrypoint_3")]
#[doc(alias = "vpglow_entrypoint_3")]
pub fn scale_colors_in_place(level: f32, vertices: &mut [N64Vertex]) {
    for vertex in vertices {
        for channel in &mut vertex.color[..3] {
            *channel = truncate_to_u8(f32::from(*channel) * level);
        }
    }
}

/// Switches the first entry whose record has the id `id` on or off; `false` if there is none.
///
/// The switch is the low byte of `enabled`.
#[doc(alias = "vpmodule_entrypoint_4")]
pub fn set_vertex_effect_enabled(
    effects: &mut VertexEffects,
    section: &VertexEffectSection,
    id: i32,
    enabled: i32,
) -> bool {
    for entry in &mut effects.entries {
        if record_of(section, entry).id == id {
            entry.enabled = enabled as u8;
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::mesh_fx::vp::wibble::{VertexWibbleWave, WibblePreset, WibbleRipple};

    struct TestWorld {
        lights: LightList,
        visible: bool,
        tests: usize,
    }

    impl TestWorld {
        fn new(visible: bool) -> TestWorld {
            TestWorld {
                lights: LightList::new(),
                visible,
                tests: 0,
            }
        }
    }

    impl WibbleTables for TestWorld {
        fn wibble_preset(&self, _id: i32) -> WibblePreset {
            WibblePreset {
                wavelength: 10.0,
                height: 1.0,
                speed: 1.0,
                shade: 1,
                wobble: 0,
                id: 0,
            }
        }

        fn wibble_ripple(&self, _wave: &VertexWibbleWave, _position: [i16; 3]) -> WibbleRipple {
            WibbleRipple {
                height: 0.0,
                uv: [0.0; 2],
            }
        }
    }

    impl VertexEffectsWorld for TestWorld {
        fn lights(&self) -> &LightList {
            &self.lights
        }

        fn frame_time(&self) -> f32 {
            0.5
        }

        fn secondary_float_in(&mut self, low: f32, _high: f32) -> f32 {
            low
        }

        fn box_is_visible(&mut self, _low: &ShortVec3, _high: &ShortVec3) -> bool {
            self.tests += 1;
            self.visible
        }
    }

    fn vertex(flags: u16, color: [u8; 4]) -> N64Vertex {
        N64Vertex {
            position: [1, 2, 3],
            flags,
            texture: [4, 5],
            color,
        }
    }

    /// A layer of `count` vertices; the vertex `i` names the base slot `i`.
    fn layer(count: usize) -> VertexList {
        let mut bytes = vec![0u8; 0x18 + 16 * count];
        bytes[0x16..0x18].copy_from_slice(&((count as u16) << 1).to_be_bytes());
        for i in 0..count {
            vertex(i as u16, [200, 100, 50, 255]).write_to(&mut bytes[0x18 + 16 * i..]);
        }
        VertexList::parse(&bytes).unwrap()
    }

    /// A section of one group (the first two of four vertices, dirty) and one record per id; every record keys one run of
    /// the first vertex of the work copy for the group.
    fn section(ids: &[i32]) -> VertexEffectSection {
        VertexEffectSection {
            grid_low: [0; 3],
            grid_high: [0; 3],
            grid_width: 1,
            grid_plane: 1,
            cell_count: 1,
            grid_scale: 1.0,
            vertex_count: 4,
            work_vertex_count: 4,
            groups: vec![VertexGroupRecord {
                first_vertex: 0,
                vertex_count: 2,
                dirty: 1,
                low: ShortVec3::new(0, 0, 0),
                high: ShortVec3::new(1, 1, 1),
                cell: 0,
            }],
            records: ids
                .iter()
                .map(|&id| VertexEffectRecord {
                    id,
                    low: ShortVec3::new(-10, -10, -10),
                    high: ShortVec3::new(10, 10, 10),
                    group_keys: vec![VertexGroupKeys {
                        offset: 0,
                        count: 2,
                    }],
                    keys: vec![1, 0, 0, 0],
                })
                .collect(),
        }
    }

    fn created(ids: &[i32]) -> (Box<VertexEffects>, VertexEffectSection, VertexList) {
        let section = section(ids);
        let mut layer = layer(4);
        let effects =
            new_vertex_effects(&TestWorld::new(true), &section, &mut layer, [255; 3]).unwrap();
        (effects, section, layer)
    }

    #[test]
    fn the_kind_is_the_range_of_the_id() {
        use VertexEffectKind::*;
        let table = [
            (0, Some(Light)),
            (1, None),
            (99, None),
            (100, Some(Scroll)),
            (199, Some(Scroll)),
            (200, Some(Flicker)),
            (299, Some(Flicker)),
            (300, None),
            (499, None),
            (500, Some(Glow)),
            (599, Some(Glow)),
            (600, None),
            (1199, None),
            (1200, Some(Wibble)),
            (1699, Some(Wibble)),
            (1700, None),
            (2099, None),
            (2100, Some(Wibble)),
            (2199, Some(Wibble)),
            (2200, None),
            (-1, None),
        ];
        for (id, kind) in table {
            assert_eq!(kind_of_id(id), kind, "id {id}");
        }
    }

    #[test]
    fn every_record_gets_an_entry_of_its_kind_switched_on() {
        let (effects, _, _) = created(&[0, 1200, 200, 500, 100]);
        let kinds: Vec<_> = effects
            .entries
            .iter()
            .map(|entry| match entry.data {
                VertexEffectData::Light(_) => 0,
                VertexEffectData::Wibble(_) => 1,
                VertexEffectData::Flicker(_) => 2,
                VertexEffectData::Glow(_) => 3,
                VertexEffectData::Scroll(_) => 4,
            })
            .collect();
        assert_eq!(kinds, [0, 1, 2, 3, 4]);
        for (i, entry) in effects.entries.iter().enumerate() {
            assert_eq!((entry.enabled, usize::from(entry.record)), (1, i));
        }
        assert_eq!((effects.base_vertices.len(), effects.work.len()), (4, 4));
    }

    #[test]
    fn a_section_without_records_has_no_effects() {
        let mut layer = layer(4);
        assert!(
            new_vertex_effects(&TestWorld::new(true), &section(&[]), &mut layer, [255; 3])
                .is_none()
        );
    }

    #[test]
    #[should_panic(expected = "record id outside every kind's range")]
    fn a_record_id_outside_every_range_stops() {
        created(&[300]);
    }

    #[test]
    #[should_panic(expected = "a group without vertices")]
    fn a_group_without_vertices_stops() {
        let mut section = section(&[200]);
        section.groups[0].vertex_count = 0;
        let mut layer = layer(4);
        let _ = new_vertex_effects(&TestWorld::new(true), &section, &mut layer, [255; 3]);
    }

    #[test]
    #[should_panic(expected = "more vertices than the work copy")]
    fn a_group_larger_than_the_work_copy_stops() {
        let mut section = section(&[200]);
        section.work_vertex_count = 1;
        let mut layer = layer(4);
        let _ = new_vertex_effects(&TestWorld::new(true), &section, &mut layer, [255; 3]);
    }

    #[test]
    #[should_panic(expected = "names vertices outside the base copy")]
    fn a_group_outside_the_base_copy_stops() {
        let mut section = section(&[200]);
        section.groups[0].first_vertex = 3;
        let mut layer = layer(4);
        let _ = new_vertex_effects(&TestWorld::new(true), &section, &mut layer, [255; 3]);
    }

    #[test]
    fn the_scatter_goes_by_the_tag_without_the_top_bit() {
        let mut work = vec![vertex(0x8002, [1, 2, 3, 4]), vertex(1, [5, 6, 7, 8])];
        work.push(vertex(0, [0; 4]));
        let mut layer = layer(4);
        scatter(&work, 2, &mut layer);
        assert_eq!(layer.vertices()[2].color, [1, 2, 3, 4]);
        assert_eq!(layer.vertices()[1].color, [5, 6, 7, 8]);
        assert_eq!(layer.vertices()[0].color, [200, 100, 50, 255]);
    }

    #[test]
    #[should_panic(expected = "tag is beyond the layer's vertices")]
    fn a_tag_beyond_the_layer_stops() {
        let work = vec![vertex(9, [0; 4])];
        scatter(&work, 1, &mut layer(4));
    }

    #[test]
    fn the_switch_keeps_the_low_byte_and_finds_the_first_record_of_the_id() {
        let (mut effects, section, _) = created(&[200, 500, 200]);
        assert!(set_vertex_effect_enabled(
            &mut effects,
            &section,
            200,
            0x1FF
        ));
        assert_eq!(effects.entries[0].enabled, 0xFF);
        assert_eq!(effects.entries[2].enabled, 1);
        assert!(set_vertex_effect_enabled(&mut effects, &section, 500, 256));
        assert_eq!(effects.entries[1].enabled, 0);
        assert!(!set_vertex_effect_enabled(&mut effects, &section, 7, 1));
    }

    #[test]
    fn the_update_skips_a_switched_off_entry() {
        let (mut effects, mut section, _) = created(&[200, 200]);
        section.groups[0].dirty = 0;
        effects.entries[0].enabled = 0;
        update_vertex_effects(&mut TestWorld::new(true), &mut effects, &mut section);
        assert_eq!(
            section.groups[0].dirty, 1,
            "the second entry marks the group"
        );
        section.groups[0].dirty = 0;
        effects.entries[1].enabled = 0;
        update_vertex_effects(&mut TestWorld::new(true), &mut effects, &mut section);
        assert_eq!(section.groups[0].dirty, 0, "no entry runs");
    }

    #[test]
    fn the_draw_rebuilds_a_dirty_group_in_view_and_clears_it() {
        let (mut effects, mut section, mut layer) = created(&[200]);
        let mut world = TestWorld::new(true);
        apply_vertex_effects(&mut world, &mut effects, &mut section, &mut layer);
        assert_eq!((world.tests, section.groups[0].dirty), (1, 0));
        apply_vertex_effects(&mut world, &mut effects, &mut section, &mut layer);
        assert_eq!(world.tests, 1, "a clean group is not tested");
    }

    #[test]
    fn the_draw_leaves_a_group_out_of_view_dirty() {
        let (mut effects, mut section, mut layer) = created(&[200]);
        let mut world = TestWorld::new(false);
        apply_vertex_effects(&mut world, &mut effects, &mut section, &mut layer);
        assert_eq!((world.tests, section.groups[0].dirty), (1, 1));
    }

    #[test]
    fn the_draw_runs_a_switched_off_entry_too() {
        let (mut effects, mut section, mut layer) = created(&[200]);
        effects.entries[0].enabled = 0;
        if let VertexEffectData::Flicker(flicker) = &mut effects.entries[0].data {
            flicker.factor = 0.5;
        }
        let mut world = TestWorld::new(true);
        apply_vertex_effects(&mut world, &mut effects, &mut section, &mut layer);
        assert_eq!(layer.vertices()[0].color[0], 100);
    }

    #[test]
    fn scaling_truncates_each_colour_channel_and_keeps_the_fourth() {
        let mut vertices = vec![vertex(0, [255, 101, 3, 77])];
        scale_colors_in_place(0.5, &mut vertices);
        assert_eq!(vertices[0].color, [127, 50, 1, 77]);
    }

    #[test]
    fn freeing_the_effects_releases_every_entry() {
        let (effects, _, _) = created(&[0, 200, 500]);
        free_vertex_effects(*effects);
    }

    fn preset(shade: u8, height: f32) -> WibblePreset {
        WibblePreset {
            wavelength: 10.0,
            height,
            speed: 1.0,
            shade,
            wobble: 0,
            id: 0,
        }
    }

    #[test]
    fn a_wibble_without_shade_does_not_shade() {
        let section = section(&[1200]);
        let wibble = wibble::new_wibble(&section, &section.records[0], &preset(0, 5.0));
        assert!(!wibble.wave.shades);
        assert_eq!(
            (wibble.wave.shade_base, wibble.wave.shade_scale),
            (255, 0.0)
        );
        let shaded = wibble::new_wibble(&section, &section.records[0], &preset(10, 5.0));
        assert!(shaded.wave.shades);
        assert_eq!(
            (shaded.wave.shade_base, shaded.wave.shade_scale),
            (245, 2.0)
        );
    }

    #[test]
    #[should_panic(expected = "0 / 0")]
    fn a_wibble_without_shade_and_amplitude_stops() {
        let section = section(&[1200]);
        let _ = wibble::new_wibble(&section, &section.records[0], &preset(0, 0.4));
    }
}
