//! The map's two models and the block that holds them (`D_801285B0`,
//! `core2/1E97EF0.c`): the layer records, the map's row, the part selectors and
//! the sections' check.
//!
//! The records of `g1/scene_map.md` T5 to T9 (declared by wave 4b's step K0-D),
//! which [`Scene::map`](super::Scene::map) holds, and the first functions of
//! that plan's block, ported by wave 4b's step K0-world (the level-0 core):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BE7F8` | [`draw_map_layer`] (F3, with the helpers H1 and H2) |
//! | `func_800BE9B0` | [`prepare_map_sections`] (F4) |
//! | `func_800BE9E4` | [`draw_opaque_map`] (F5) |
//! | `func_800BEA24` | [`draw_translucent_map`] (F6) |
//! | `func_800BF3E4` | [`MapModel::has_translucent_pass`] (F21) |
//! | `func_800BF774` | [`apply_part_selectors`] (F30) |
//!
//! The rest of the plan (F7 to F20, F22 to F29, F31 to F37) is ported by
//! the plan's rest; `func_800BF744` (F29, `PartSelectors::set`) and the
//! sections' byte accessor `func_800BF8B0`/`func_800BFAA4` (F35) are among
//! them.
//!
//! Original globals: `D_801285B0` is [`MapModel`]; its byte +0x77, which
//! `func_800BE9B0` and `func_800BF3E4` test, is the number of the sections'
//! records ([`MapSections::records`], P4-04: Q-4dL7-26), taken as a byte
//! (O1: the original keeps the count in one byte).
//!
//! Equivalence decisions:
//!
//! * `func_800BE9B0` hands the block's address to the sections' leaf
//!   (`_gcmapsects_entrypoint_17`); the leaf reads the block through
//!   [`SceneState`], so the up-call
//!   ([`SceneWorld::prepare_sections_for_draw`]) takes no argument.
//! * `func_800BE7F8` draws one layer. The original is called with the frame's
//!   draw context and the layer's number; the port takes the display list
//!   and the [`MapLayer`]. The settings of the draw are set in the original's
//!   order and the draw is given no position, no rotation and no offset
//!   (NULL in the original, `None` here: `ModelRenderWorld::draw_model` takes
//!   them as options, Q-4b1-19). The vertex-set index is a byte the original
//!   uses unchecked; the port panics for an index beyond the two sets the
//!   record holds (see [`draw_map_layer`]).
//! * `func_800BE9E4` and `func_800BEA24` return no value in the port (the C
//!   declares an `int` the code never sets); the sections' draw leaves take
//!   the display list in place of the original's block address and actor
//!   argument, the leaves read the block through [`SceneState`].
//! * `func_800BF774` is `func_800BFD00`'s twin for the sky's selectors (the
//!   two functions compute the same); this function serves the map's block
//!   and carries only `func_800BF774`'s name, the sky's copy is `scene_draw`'s.
//!   The selectors come as an argument, since the caller copies them out of
//!   the state before the up-calls (the plan's F30).

use super::{MapLayer, SceneState, SceneWorld};
use crate::actors::framework::world::{
    AssetRef, MeshGroupsRef, ModelRenderWorld, ModelSectionRef, PointLightGridRef, TextureBlockRef,
    VertexBufferRef, ZoneSetRef,
};
use crate::world::manager::ManagerWorld;
use bt_core::math::vec3::IntVec3;
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::{GeometryTable, ModelPointsHandle};

/// A layer's vertex effects (4d L6, `world::scene`'s vertex-effect module).
/// **Provisional declaration of wave 4b's step K0-D** (R-field): the owner is
/// 4d's leaf, which completes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VertexEffects {}

/// One section of the map (4d L7 `scene_map_sections`, its `MapSection`).
/// **Provisional declaration of wave 4b's step K0-world** (R-leaf): the
/// owner is 4d's leaf, which gives the record its fields; the root only
/// counts the records.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapSection {}

/// The map sections' state (`MapModel` +0x68 to +0x83; 4d L7
/// `scene_map_sections`). **Provisional declaration** (R-leaf, P4-04:
/// Q-4dL7-7, Q-4dL7-26): the owner is 4d's leaf, which completes it. Wave
/// 4b's step K0-D declared it empty; step K0-world added `records`, which
/// the root's `func_800BE9B0` and `func_800BF3E4` read through their count
/// (`MapModel` +0x77, the plan's `sections.records.len() as u8`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapSections {
    /// +0x68, count +0x77.
    pub records: Vec<MapSection>,
}

/// T5 \[fixed\]. One of the two models of a map (0x2C bytes of `D_801285B0`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapLayerRecord {
    /// +0x00: the model's collision list \[O14\].
    pub collision: Option<ModelSectionRef>,
    /// +0x04: the model's mesh groups; also the key of its mesh effects.
    pub mesh_groups: Option<MeshGroupsRef>,
    /// +0x08: the grid of the map's point lights over the layer.
    pub point_lights: Option<PointLightGridRef>,
    /// +0x0C.
    pub model: Option<AssetRef>,
    /// +0x10: the two vertex sets; the second only where effects write vertices.
    pub vertex_sets: [Option<VertexBufferRef>; 2],
    /// +0x18: the model's vertex-effect section.
    pub vertex_effect_section: Option<ModelSectionRef>,
    /// +0x1C: the layer's vertex effects (4d, L6).
    pub vertex_effects: Option<Box<VertexEffects>>,
    /// +0x20: the model's zone section.
    pub zone_section: Option<ModelSectionRef>,
    /// +0x24.
    pub textures: Option<TextureBlockRef>,
    /// +0x28: 0 for none.
    pub anim_texture_slot: u8,
    /// +0x29: which vertex set is drawn, 0 or 1 (flipped with `^ 1`).
    pub vertex_set: u8,
    /// +0x2A \[O1: the setter stores the low byte of its argument\].
    pub collision_enabled: u8,
    /// +0x2B [O1: as +0x2A; compared with the caller's `int`].
    pub visible: u8,
}

/// T6 \[fixed: the fields the root reads\]. The map's row of the map-model
/// table (14 bytes copied to +0x58; ROM content; the leaf `map_model`
/// owns the table and names the rest).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapModelRow {
    /// +0x58.
    pub map: i16,
    /// +0x5A, +0x5C: the asset ids of the two models, 0 for none.
    pub opaque_model: u16,
    pub translucent_model: u16,
    /// +0x5E, +0x61: added to the grid's bounds, per axis.
    pub low_margin: [i8; 3],
    pub high_margin: [i8; 3],
    /// +0x64 [P4-04: Q-4dL7-7, L7 `map_model.md`]: the second vertex set's bytes.
    pub second_vertex_set: [u8; 2],
}

/// T7 \[fixed\]. The values the draw gives the model's switchable parts
/// (`D_801285B0` +0x88 and `D_80128770` +0x30: a count and 59 words).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartSelectors {
    /// The highest part set so far.
    pub highest: i32,
    /// Part `n` (1-based) is `values[n - 1]`.
    pub values: [i32; PartSelectors::CAPACITY],
}

impl Default for PartSelectors {
    fn default() -> Self {
        PartSelectors {
            highest: 0,
            values: [0; PartSelectors::CAPACITY],
        }
    }
}

impl PartSelectors {
    /// R-4.11: the original has room for 59 and does not test.
    pub const CAPACITY: usize = 59;
}

/// F30 \[fixed\]. Gives the draw settings every part's value, from part 1 to
/// the highest (ascending, as the original). The caller copies the selectors
/// out of the state.
///
/// # Panics
///
/// If `highest` is above [`PartSelectors::CAPACITY`]: the original would read
/// the words behind the block's selectors (the point buffer and the zone
/// set). `PartSelectors::set` never lets `highest` get there (the plan's
/// Q-4b1-6), so no value of the game reaches the panic.
#[doc(alias = "func_800BF774")]
pub fn apply_part_selectors<W: ModelRenderWorld>(world: &mut W, selectors: &PartSelectors) {
    assert!(
        selectors.highest <= PartSelectors::CAPACITY as i32,
        "part selectors: the highest part is beyond the 59 the block has room for"
    );
    for part in 1..=selectors.highest {
        world.set_part_selector(part, selectors.values[(part - 1) as usize]);
    }
}

/// T8 \[fixed\]. What the map sections say to the world-bounds check. \[O2: the function makes exactly these\]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionCheck {
    /// The map has no sections: the bounds decide (0).
    NoSections = 0,
    /// The sections hold the player: no bounds check (1).
    Covered = 1,
    /// The sections lost the player: as outside the bounds (2).
    Lost = 2,
}

/// T9 \[fixed\]. The map model's block `D_801285B0` (0x1B4 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapModel {
    /// +0x00.
    pub layers: [MapLayerRecord; 2],
    /// +0x58.
    pub row: MapModelRow,
    /// +0x66: named by the leaf `map_model`.
    pub unknown_66: [u8; 2],
    /// +0x68..+0x83 \[P4-04: Q-4dL7-7, Q-4dL7-26; R-leaf\]: the leaf
    /// `map_sections`' state, 4d L7's `MapSections`; +0x77 is its records'
    /// count (`sections.records.len() as u8`, O1), read by
    /// `sections_enabled` (was the field `sections_enabled`, and `unknown_78`).
    pub sections: MapSections,
    /// +0x84: 0, 1 or 2 once worked out; -1 before [4b: the result is an `i32`].
    pub light_state: i8,
    /// +0x85: the tint the layers are drawn with.
    pub tint: [u8; 3],
    /// +0x88.
    pub part_selectors: PartSelectors,
    /// +0x178: the point buffer the layers' draw fills.
    pub points: Option<ModelPointsHandle>,
    /// +0x17C: the map's zone set.
    pub zones: Option<ZoneSetRef>,
    /// +0x180, +0x18C: the opaque layer's box.
    pub opaque_bounds: (IntVec3, IntVec3),
    /// +0x198, +0x1A4: the box of both layers.
    pub bounds: (IntVec3, IntVec3),
    /// +0x1B0: the model of the layer the last map query hit (Q-4b1-2).
    pub last_hit_model: Option<AssetRef>,
}

impl MapModel {
    /// The sections' byte (`MapModel` +0x77): the number of the sections'
    /// records, kept in one byte (O1). The plan's F35 (`func_800BF8B0`,
    /// `func_800BFAA4`) is this accessor; its step is the plan's rest, which
    /// takes this helper over under its name.
    fn sections_byte(&self) -> u8 {
        self.sections.records.len() as u8
    }

    /// F21 \[fixed\]. Whether the frame draws a translucent pass: a
    /// translucent model, and an opaque model or sections.
    #[doc(alias = "func_800BF3E4")]
    pub fn has_translucent_pass(&self) -> bool {
        (self.row.opaque_model != 0 || self.sections_byte() != 0) && self.row.translucent_model != 0
    }
}

/// F4 \[fixed\]. With sections: the sections' step before the frame's draw.
#[doc(alias = "func_800BE9B0")]
pub fn prepare_map_sections<W: SceneState + SceneWorld>(world: &mut W) {
    if world.scene().map.sections_byte() != 0 {
        world.prepare_sections_for_draw();
    }
}

/// What the layers' draw reaches: the map's state, the scene's up-calls (the
/// vertex effects, the sections' draw), the draw settings and the world's
/// update switch. Every world that has the four traits has it.
pub trait MapDraw: SceneState + SceneWorld + ModelRenderWorld + ManagerWorld {}

impl<W: SceneState + SceneWorld + ModelRenderWorld + ManagerWorld> MapDraw for W {}

/// The draw distance the map's layers are drawn with.
const MAP_DRAW_DISTANCE: f32 = 29999.0;

/// The environment alpha of the map's layers (the tint's three bytes are the
/// colour).
const MAP_ENV_ALPHA: i32 = 255;

/// The vertex buffer a layer is drawn from now: its `vertex_set`'s one of the
/// two.
///
/// # Panics
///
/// If the layer's `vertex_set` is not 0 or 1. The original indexes the
/// record's words by the byte without a test (a 2 reads the layer's vertex
/// effect section as a vertex block); the byte is 0 from the set-up on and
/// only `^ 1` changes it (plan T5), so no state of the game reaches the panic.
fn layer_vertices<W: SceneState>(world: &W, layer: MapLayer) -> Option<VertexBufferRef> {
    let record = &world.scene().map.layers[layer as usize];
    *record
        .vertex_sets
        .get(usize::from(record.vertex_set))
        .expect("map layer: the vertex set index is beyond the record's two vertex sets")
}

/// H1 \[preferred\]. The draw settings of a layer, in the original's order, up
/// to the geometry table.
fn set_up_layer_draw<W: MapDraw>(world: &mut W, layer: MapLayer) {
    let map = &world.scene().map;
    let (points, zones, tint) = (map.points, map.zones, map.tint);
    world.set_point_buffer(points);
    if layer == MapLayer::Opaque {
        world.set_zone_state(zones);
    }
    world.set_render_mode(match layer {
        MapLayer::Opaque => 1,
        MapLayer::Translucent => 2,
    });
    let slot = world.scene().map.layers[layer as usize].anim_texture_slot;
    if slot != 0 {
        world.set_anim_texture_slot(slot);
    }
    world.set_env_colour(tint[0], tint[1], tint[2], MAP_ENV_ALPHA);
    let textures = world.scene().map.layers[layer as usize].textures;
    world.set_texture_block(textures);
    let vertices = layer_vertices(world, layer);
    world.set_vertex_block(vertices);
    world.set_draw_distance(MAP_DRAW_DISTANCE);
    world.set_frustum_test(false);
    world.select_geometry_table(GeometryTable::Scaled);
}

/// H2 \[preferred\]. The flip of a layer's vertex sets: the mesh groups get
/// the set just drawn as their other list, the layer's index changes, then the
/// mesh groups get the new set as their list. The index changes whether the
/// layer has mesh groups or not.
fn flip_layer_vertices<W: MapDraw>(world: &mut W, layer: MapLayer) {
    if let Some(groups) = world.scene().map.layers[layer as usize].mesh_groups {
        let drawn = layer_vertices(world, layer);
        world.set_mesh_group_other_vertices(groups, drawn);
    }
    world.scene_mut().map.layers[layer as usize].vertex_set ^= 1;
    if let Some(groups) = world.scene().map.layers[layer as usize].mesh_groups {
        let next = layer_vertices(world, layer);
        world.set_mesh_group_vertices(groups, next);
    }
}

/// F3 \[fixed\]. Draws a layer that has a model and is visible: the part
/// selectors, the settings of H1, the draw, the vertex effects, and with a
/// second vertex set and the world's update enabled the flip of the sets (H2).
/// A layer without a model, or whose `visible` byte is 0, is not touched.
///
/// # Panics
///
/// If the layer's `vertex_set` is not 0 or 1 (see `layer_vertices`): the
/// original would read the record's words behind the two vertex sets.
#[doc(alias = "func_800BE7F8")]
pub fn draw_map_layer<W: MapDraw>(world: &mut W, list: &mut DisplayList, layer: MapLayer) {
    let record = &world.scene().map.layers[layer as usize];
    let Some(model) = record.model else {
        return;
    };
    if record.visible == 0 {
        return;
    }
    let selectors = world.scene().map.part_selectors;
    apply_part_selectors(world, &selectors);
    set_up_layer_draw(world, layer);
    world.draw_model(list, None, None, 1.0, None, Some(model));
    let record = &mut world.scene_mut().map.layers[layer as usize];
    if let Some(mut effects) = record.vertex_effects.take() {
        let section = record.vertex_effect_section;
        let vertices = layer_vertices(world, layer);
        world.apply_vertex_effects(&mut effects, section, vertices);
        world.scene_mut().map.layers[layer as usize].vertex_effects = Some(effects);
    }
    if world.scene().map.layers[layer as usize].vertex_sets[1].is_some()
        && world.update_enabled() != 0
    {
        flip_layer_vertices(world, layer);
    }
}

/// F5 \[fixed\]. The opaque layer, then with sections their opaque models.
/// \[D\]: the original's `int` has no result.
#[doc(alias = "func_800BE9E4")]
pub fn draw_opaque_map<W: MapDraw>(world: &mut W, list: &mut DisplayList) {
    draw_map_layer(world, list, MapLayer::Opaque);
    if world.scene().map.sections_byte() != 0 {
        world.draw_opaque_sections(list);
    }
}

/// F6 \[fixed\]. The translucent layer, then with sections their translucent
/// models. \[D\]: the original's `int` has no result.
#[doc(alias = "func_800BEA24")]
pub fn draw_translucent_map<W: MapDraw>(world: &mut W, list: &mut DisplayList) {
    draw_map_layer(world, list, MapLayer::Translucent);
    if world.scene().map.sections_byte() != 0 {
        world.draw_translucent_sections(list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::scene::Scene;

    #[test]
    fn the_part_selectors_have_room_for_59_parts() {
        assert_eq!(PartSelectors::CAPACITY, 59);
        let selectors = PartSelectors::default();
        assert_eq!(selectors.highest, 0);
        assert_eq!(selectors.values.len(), PartSelectors::CAPACITY);
        assert_eq!(SectionCheck::NoSections as i32, 0);
        assert_eq!(SectionCheck::Covered as i32, 1);
        assert_eq!(SectionCheck::Lost as i32, 2);
    }

    /// A world that is only the scene's state.
    struct StateOnly(Scene);

    impl SceneState for StateOnly {
        fn scene(&self) -> &Scene {
            &self.0
        }

        fn scene_mut(&mut self) -> &mut Scene {
            &mut self.0
        }
    }

    #[test]
    fn a_layer_is_drawn_from_the_vertex_set_it_names() {
        let mut world = StateOnly(Scene::default());
        let layer = &mut world.0.map.layers[MapLayer::Translucent as usize];
        layer.vertex_sets = [Some(VertexBufferRef(7)), Some(VertexBufferRef(9))];
        assert_eq!(
            layer_vertices(&world, MapLayer::Translucent),
            Some(VertexBufferRef(7))
        );
        world.0.map.layers[1].vertex_set = 1;
        assert_eq!(
            layer_vertices(&world, MapLayer::Translucent),
            Some(VertexBufferRef(9))
        );
        assert_eq!(layer_vertices(&world, MapLayer::Opaque), None);
    }

    #[test]
    #[should_panic(
        expected = "map layer: the vertex set index is beyond the record's two vertex sets"
    )]
    fn a_vertex_set_index_beyond_the_two_sets_panics() {
        let mut world = StateOnly(Scene::default());
        world.0.map.layers[0].vertex_set = 2;
        let _ = layer_vertices(&world, MapLayer::Opaque);
    }

    #[test]
    fn a_translucent_pass_needs_a_translucent_model_and_an_opaque_one_or_sections() {
        let mut map = MapModel::default();
        assert!(!map.has_translucent_pass());
        map.row.translucent_model = 7;
        assert!(!map.has_translucent_pass());
        map.row.opaque_model = 1;
        assert!(map.has_translucent_pass());
        map.row.opaque_model = 0;
        map.sections.records = vec![MapSection::default(); 3];
        assert!(map.has_translucent_pass());
        map.row.translucent_model = 0;
        assert!(!map.has_translucent_pass());
    }
}
