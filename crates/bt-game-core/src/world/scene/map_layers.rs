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
//! | `func_800BE7F8` | [`draw_map_layer`] (F3, with the helper H1 and the sky's H5) |
//! | `func_800BE9B0` | [`prepare_map_sections`] (F4) |
//! | `func_800BE9E4` | [`draw_opaque_map`] (F5) |
//! | `func_800BEA24` | [`draw_translucent_map`] (F6) |
//! | `func_800BF3E4` | [`MapModel::has_translucent_pass`] (F21) |
//! | `func_800BF774` | [`apply_part_selectors`] (F30) |
//!
//! and the plan's rest, part `rest_scene_map_a` (wave 4b):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BEA88` | [`MapModel::layer_mesh_groups`] (F7) |
//! | `func_800BEAAC` | [`section_value_at`] (F8) |
//! | `func_800BEAF4` | [`refresh_map_sections`] (F9) |
//! | `func_800BEB28` | [`MapModel::layer_model`] (F10) |
//! | `func_800BEB64` | [`MapModel::layer_vertices`] (F11) |
//! | `func_800BEB98` | [`MapModel::layer_vertex_set_count`] (F12) |
//! | `func_800BEBD4` | [`layer_light_section`] (F13) |
//! | `func_800BEC10` | [`MapModel::points`] (F14) |
//! | `func_800BEC1C` | [`MapModel::zones`] (F15) |
//! | `func_800BEC28` | [`MapModel::layer_zone_section`] (F16) |
//! | `func_800BEC4C` | [`MapModel::grid_bounds`] (F17) |
//! | `func_800BECCC` | [`MapModel::floor_level`] (F18) |
//! | `func_800BECE0` | [`MapModel::opaque_bounds`] (F19) |
//! | `func_800BED18` | [`MapModel::play_bounds`] (F20) |
//! | `func_800BF420` | [`free_map_model`] (F22) |
//! | `func_800BF48C` | [`MapModel::set_tint`] (F23) |
//! | `func_800BF4A4` | [`MapModel::set_layer_collision_enabled`] (F24) |
//! | `func_800BF710` | [`update_map_sections`] (F32) |
//! | `func_800BF8BC` | [`load_map_model`] (F34) |
//!
//! and the plan's rest, part `rest_scene_map_b` (wave 4b):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BF4DC` | [`set_layer_visible`] (F25) |
//! | `func_800BF544` | [`set_layer_mesh_effects_enabled_except`] (F26) |
//! | `func_800BF68C` | [`finish_map_model_load`] (F27) |
//! | `func_800BF6B8` | [`section_check`] (F28) |
//! | `func_800BF704` | [`Scene::map_model`] (F31) |
//! | `func_800BF744` | [`PartSelectors::set`] (F29) |
//! | `func_800BF7E0` | [`update_map_lighting`] (F33) |
//! | `func_800BF8B0`, `func_800BFAA4` | [`MapModel::sections_enabled`] (F35) |
//! | `func_800BF8E4` | [`map_light_state`] (F36) |
//! | `func_800BF99C` | [`set_layer_effect_enabled`] (F37) |
//!
//! Dropped (D-20, the heap becomes Rust ownership): `func_800BF58C`, the
//! defragmentation of the block's pointers (the point buffer, the zone set,
//! the mesh groups, the vertex effects, the point-light grids and the
//! sections' records): the handles are not moved in the port.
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

//! * `func_800BEAAC` hands the point and the caller's float to the sections'
//!   leaf (`_gcmapsects_entrypoint_6`), which writes the float only when it
//!   answers 1. The port asks [`GeometryWorld::section_water_level_at`]
//!   (P2-113) and writes the float for a `Some` (the plan's \[O6\]).
//! * `func_800BEBD4` hands the layer's model to `func_800B27A0`, which is
//!   `bt_assets`' section at the model's offset +0x38
//!   ([`Section::VertexNormals`]); the original's `int` without a `return`
//!   leaves that result in the result register, which the caller uses. A
//!   layer without a model has no section to ask for: the original would read
//!   the model's header through a NULL pointer, the port panics (see
//!   [`layer_light_section`]).
//! * `func_800BEC4C` (K&R, one argument more than `func_800BECE0` takes) copies
//!   the opaque layer's box into the caller's corners before it divides
//!   (plan X1), adds the row's margins as 32-bit sums (they wrap) and so
//!   stops for a divisor of 0 with the copies in place.
//! * `func_800BECCC` converts the box's low y to a float with the machine's
//!   rounding (a `cvt.s.w`), as `as f32` does.
//! * `func_800BF420` and `func_800BF8BC` hand the block's address (and the
//!   map) to the leaf `gcmapDll` (`_gcmapDll_entrypoint_4` and `_6`); the leaf
//!   reads the block through [`SceneState`], so the up-calls take no block.
//!   `func_800BEAF4` and `func_800BF710` do the same for the sections'
//!   `_gcmapsects_entrypoint_8` and `_9`.
//! * `func_800BF48C` and `func_800BF4A4` store the low byte of their
//!   arguments (raw, plan O1); `func_800BF4A4` writes only a layer that has a
//!   collision list and has no caller in the game.

use super::sky_layers::flip_vertex_sets;
use super::{MapLayer, Scene, SceneState, SceneWorld};
use crate::actors::framework::world::{
    AssetRef, LightingWorld, MeshGroupsRef, ModelRenderWorld, ModelSectionRef, ModelWorld,
    PointLightGridRef, TextureBlockRef, VertexBufferRef, ZoneSetRef,
};
use crate::world::manager::{ManagerWorld, MapId};
use crate::world::spatial::GeometryWorld;
use bt_assets::model::Section;
use bt_core::math::spatial::divide_bounds_down;
use bt_core::math::vec3::{IntVec3, Vec3};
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

    /// F29 \[fixed; O5 narrowed: Q-4b1-6\]. Stores a part's value and raises
    /// `highest` to the part.
    ///
    /// # Panics
    ///
    /// For a part outside 1 to 59: the original writes the count itself for a
    /// part of 0 and the words behind the block's selectors above 59 (a
    /// narrowed domain: the game's callers set parts 1 and up).
    #[doc(alias = "func_800BF744")]
    #[doc(alias = "func_800BFCD0")]
    pub fn set(&mut self, part: i32, value: i32) {
        assert!(
            (1..=PartSelectors::CAPACITY as i32).contains(&part),
            "part selectors: the part is one of the 59 the block has room for"
        );
        self.values[(part - 1) as usize] = value;
        if part > self.highest {
            self.highest = part;
        }
    }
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
    /// F35 \[fixed\]. The sections' byte (`MapModel` +0x77): the number of
    /// the sections' records, kept in one byte (O1; Q-4dL7-26). The original
    /// has two copies of the getter: `func_800BF8B0` reads the byte, and
    /// `func_800BFAA4` asks `func_800BF704` for the block and reads it there.
    /// `func_800BF8B0` has no caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BF8B0")]
    #[doc(alias = "func_800BFAA4")]
    pub fn sections_enabled(&self) -> u8 {
        self.sections.records.len() as u8
    }

    /// A layer's record.
    pub fn layer(&self, layer: MapLayer) -> &MapLayerRecord {
        &self.layers[layer as usize]
    }

    /// A layer's record, to write.
    pub fn layer_mut(&mut self, layer: MapLayer) -> &mut MapLayerRecord {
        &mut self.layers[layer as usize]
    }

    /// F7 \[fixed\]. A layer's mesh groups. \[D\]: the decomp calls it the
    /// collision data; the address is the block's +0x04.
    #[doc(alias = "func_800BEA88")]
    pub fn layer_mesh_groups(&self, layer: MapLayer) -> Option<MeshGroupsRef> {
        self.layer(layer).mesh_groups
    }

    /// The model of a layer whose light section is asked for
    /// ([`layer_light_section`]).
    ///
    /// # Panics
    ///
    /// For a layer without a model (see [`layer_light_section`]).
    fn light_model(&self, layer: MapLayer) -> AssetRef {
        self.layer_model(layer)
            .expect("map layer: the light section of a layer without a model")
    }

    /// F10 \[fixed\]. A layer's model.
    #[doc(alias = "func_800BEB28")]
    pub fn layer_model(&self, layer: MapLayer) -> Option<AssetRef> {
        self.layer(layer).model
    }

    /// F11 \[fixed\]. The vertex set a layer is drawn from now.
    ///
    /// # Panics
    ///
    /// If the layer's `vertex_set` is not 0 or 1. The original indexes the
    /// record's words by the byte without a test (a 2 reads the layer's
    /// vertex-effect section as a vertex block); the byte is 0 from the
    /// set-up on and only `^ 1` changes it (plan T5), so no state of the game
    /// reaches the panic.
    #[doc(alias = "func_800BEB64")]
    pub fn layer_vertices(&self, layer: MapLayer) -> Option<VertexBufferRef> {
        let record = self.layer(layer);
        *record
            .vertex_sets
            .get(usize::from(record.vertex_set))
            .expect("map layer: the vertex set index is beyond the record's two vertex sets")
    }

    /// F12 \[fixed\]. 2 for a layer with a second vertex set, else 1.
    #[doc(alias = "func_800BEB98")]
    pub fn layer_vertex_set_count(&self, layer: MapLayer) -> i32 {
        if self.layer(layer).vertex_sets[1].is_some() {
            2
        } else {
            1
        }
    }

    /// F14 \[fixed\]. The point buffer.
    #[doc(alias = "func_800BEC10")]
    pub fn points(&self) -> Option<ModelPointsHandle> {
        self.points
    }

    /// F15 \[fixed\]. The zone set (`map_has_zones` is `is_some()`).
    #[doc(alias = "func_800BEC1C")]
    pub fn zones(&self) -> Option<ZoneSetRef> {
        self.zones
    }

    /// F16 \[fixed\]. A layer's zone section.
    #[doc(alias = "func_800BEC28")]
    pub fn layer_zone_section(&self, layer: MapLayer) -> Option<ModelSectionRef> {
        self.layer(layer).zone_section
    }

    /// F17 \[fixed; O6 exception X1\]. The opaque layer's box divided down by
    /// `divisor` and widened by the row's margins (added as 32-bit sums, which
    /// wrap). The corners are stored before the division, which stops for a
    /// divisor of 0.
    ///
    /// # Panics
    ///
    /// For a `divisor` of 0 (the original stops the game), with `low` and
    /// `high` holding the box's corners as the stop leaves them.
    #[doc(alias = "func_800BEC4C")]
    pub fn grid_bounds(&self, low: &mut IntVec3, high: &mut IntVec3, divisor: i32) {
        (*low, *high) = self.opaque_bounds();
        divide_bounds_down(low, high, divisor);
        let (below, above) = (self.row.low_margin, self.row.high_margin);
        low.x = low.x.wrapping_add(i32::from(below[0]));
        low.y = low.y.wrapping_add(i32::from(below[1]));
        low.z = low.z.wrapping_add(i32::from(below[2]));
        high.x = high.x.wrapping_add(i32::from(above[0]));
        high.y = high.y.wrapping_add(i32::from(above[1]));
        high.z = high.z.wrapping_add(i32::from(above[2]));
    }

    /// F18 \[fixed\]. The y of the opaque box's low corner, as a float.
    #[doc(alias = "func_800BECCC")]
    pub fn floor_level(&self) -> f32 {
        self.opaque_bounds.0.y as f32
    }

    /// F19 \[fixed\]. The opaque layer's box. K&R: `grid_bounds` passes a third
    /// argument it does not take.
    #[doc(alias = "func_800BECE0")]
    pub fn opaque_bounds(&self) -> (IntVec3, IntVec3) {
        self.opaque_bounds
    }

    /// F20 \[fixed, 4b\]. The box of both layers.
    #[doc(alias = "func_800BED18")]
    pub fn play_bounds(&self) -> (IntVec3, IntVec3) {
        self.bounds
    }

    /// F23 \[fixed\]. Stores the low bytes \[raw\].
    #[doc(alias = "func_800BF48C")]
    pub fn set_tint(&mut self, red: i32, green: i32, blue: i32) {
        self.tint = [red as u8, green as u8, blue as u8];
    }

    /// F24 \[fixed\]. Stores the low byte, only for a layer with a collision
    /// list \[O1\]. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BF4A4")]
    pub fn set_layer_collision_enabled(&mut self, layer: MapLayer, enabled: u32) {
        let record = self.layer_mut(layer);
        if record.collision.is_some() {
            record.collision_enabled = enabled as u8;
        }
    }

    /// F21 \[fixed\]. Whether the frame draws a translucent pass: a
    /// translucent model, and an opaque model or sections.
    #[doc(alias = "func_800BF3E4")]
    pub fn has_translucent_pass(&self) -> bool {
        (self.row.opaque_model != 0 || self.sections_enabled() != 0)
            && self.row.translucent_model != 0
    }
}

impl Scene {
    /// F31 \[fixed\]. The map's block, as the leaves and `kit::section` reach
    /// it. In the original a getter of the block's address (15 callers).
    #[doc(alias = "func_800BF704")]
    pub fn map_model(&self) -> &MapModel {
        &self.map
    }
}

/// F4 \[fixed\]. With sections: the sections' step before the frame's draw.
#[doc(alias = "func_800BE9B0")]
pub fn prepare_map_sections<W: SceneState + SceneWorld>(world: &mut W) {
    if world.scene().map.sections_enabled() != 0 {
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

/// The vertex buffer a layer is drawn from now ([`MapModel::layer_vertices`]).
fn layer_vertices<W: SceneState>(world: &W, layer: MapLayer) -> Option<VertexBufferRef> {
    world.scene().map.layer_vertices(layer)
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

/// F3 \[fixed\]. Draws a layer that has a model and is visible: the part
/// selectors, the settings of H1, the draw, the vertex effects, and with a
/// second vertex set and the world's update enabled the flip of the sets (the
/// sky's H5, [`flip_vertex_sets`]).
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
    let record = &world.scene().map.layers[layer as usize];
    let (groups, sets, shown) = (
        record.mesh_groups,
        record.vertex_sets,
        usize::from(record.vertex_set),
    );
    let next = flip_vertex_sets(world, groups, sets, shown);
    world.scene_mut().map.layers[layer as usize].vertex_set = next as u8;
}

/// F5 \[fixed\]. The opaque layer, then with sections their opaque models.
/// \[D\]: the original's `int` has no result.
#[doc(alias = "func_800BE9E4")]
pub fn draw_opaque_map<W: MapDraw>(world: &mut W, list: &mut DisplayList) {
    draw_map_layer(world, list, MapLayer::Opaque);
    if world.scene().map.sections_enabled() != 0 {
        world.draw_opaque_sections(list);
    }
}

/// F6 \[fixed\]. The translucent layer, then with sections their translucent
/// models. \[D\]: the original's `int` has no result.
#[doc(alias = "func_800BEA24")]
pub fn draw_translucent_map<W: MapDraw>(world: &mut W, list: &mut DisplayList) {
    draw_map_layer(world, list, MapLayer::Translucent);
    if world.scene().map.sections_enabled() != 0 {
        world.draw_translucent_sections(list);
    }
}

/// F8 \[fixed, 4b\]. 0 on a map without sections (`value` untouched); else
/// what [`GeometryWorld::section_water_level_at`] answers (P2-113): 1 and the
/// level through `value` for `Some(level)`, 0 for `None` \[O6: the float is
/// written only on that path, and the callers read their variable after
/// either path\].
#[doc(alias = "func_800BEAAC")]
pub fn section_value_at<W: SceneState + GeometryWorld>(
    world: &mut W,
    point: &Vec3,
    value: &mut f32,
) -> i32 {
    if world.scene().map.sections_enabled() == 0 {
        return 0;
    }
    match world.section_water_level_at(point) {
        Some(level) => {
            *value = level;
            1
        }
        None => 0,
    }
}

/// F9 \[fixed\]. With sections: the sections' refresh (one caller, the party).
#[doc(alias = "func_800BEAF4")]
pub fn refresh_map_sections<W: SceneState + SceneWorld>(world: &mut W) {
    if world.scene().map.sections_enabled() != 0 {
        world.refresh_sections();
    }
}

/// F13 \[fixed\]. The section of a layer's model that the point lights
/// recolour (the model's vertex normals, `func_800B27A0`). \[D\]: the
/// original's `int` has no `return`; the callee's result is used.
///
/// # Panics
///
/// For a layer without a model: the original reads the model's header through
/// a NULL pointer. Its caller asks only for a layer that has point lights,
/// which the set-up gives only to a layer with a model. Glitch candidate.
#[doc(alias = "func_800BEBD4")]
pub fn layer_light_section<W: SceneState + ModelWorld>(
    world: &mut W,
    layer: MapLayer,
) -> Option<ModelSectionRef> {
    let model = world.scene().map.light_model(layer);
    world.model_section(model, Section::VertexNormals)
}

/// F22 \[fixed\]. Frees the map's models (the leaf's step).
#[doc(alias = "func_800BF420")]
pub fn free_map_model<W: SceneWorld>(world: &mut W) {
    world.free_map_model_data();
}

/// F32 \[fixed\]. With sections: their frame.
#[doc(alias = "func_800BF710")]
pub fn update_map_sections<W: SceneState + SceneWorld>(world: &mut W) {
    if world.scene().map.sections_enabled() != 0 {
        world.update_sections();
    }
}

/// F34 \[fixed\]. Loads the map's models (the leaf's step with the map).
#[doc(alias = "func_800BF8BC")]
pub fn load_map_model<W: SceneWorld>(world: &mut W, map: MapId) {
    world.load_map_textures(map);
}

/// F25 \[fixed\]. Makes a layer visible or not: when the value differs from
/// the stored byte and the layer has mesh groups, switches their mesh
/// effects (K&R: the value reaches the callee in its register); then stores
/// the low byte.
///
/// The comparison is made on the whole `int` against the stored byte, so a
/// value of 256 differs from a stored 0 (the effects are switched with 256)
/// and stores 0.
#[doc(alias = "func_800BF4DC")]
pub fn set_layer_visible<W: SceneState + SceneWorld>(world: &mut W, layer: MapLayer, visible: i32) {
    let record = world.scene().map.layer(layer);
    if visible != i32::from(record.visible)
        && let Some(groups) = record.mesh_groups
    {
        world.set_mesh_effects_enabled(groups, visible);
    }
    world.scene_mut().map.layer_mut(layer).visible = visible as u8;
}

/// F26 \[fixed\]. Switches a layer's mesh effects but for the kinds of a
/// mask. No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800BF544")]
pub fn set_layer_mesh_effects_enabled_except<W: SceneState + SceneWorld>(
    world: &mut W,
    layer: MapLayer,
    enabled: i32,
    kinds: u32,
) {
    if let Some(groups) = world.scene().map.layer(layer).mesh_groups {
        world.set_mesh_effects_enabled_except(groups, enabled, kinds);
    }
}

/// F27 \[fixed\]. The leaf's set-up of both layers (lights, effects,
/// textures), then the light state back to "not worked out" (-1).
#[doc(alias = "func_800BF68C")]
pub fn finish_map_model_load<W: SceneState + SceneWorld>(world: &mut W) {
    world.set_up_map_layers();
    world.scene_mut().map.light_state = -1;
}

/// F28 \[fixed\]. What the sections say to the world-bounds check: nothing
/// for a map without sections, else whether they lost the player.
#[doc(alias = "func_800BF6B8")]
pub fn section_check<W: SceneState + SceneWorld>(world: &mut W) -> SectionCheck {
    if world.scene().map.sections_enabled() == 0 {
        return SectionCheck::NoSections;
    }
    if world.sections_lost_player() {
        SectionCheck::Lost
    } else {
        SectionCheck::Covered
    }
}

/// F33 \[fixed\]. A frame of the layers' lighting: each layer's point lights
/// (the layer's vertices, its light section, its number of vertex sets), then
/// each layer's vertex effects. Both layers' lights come before either
/// layer's vertex effects.
///
/// # Panics
///
/// For a layer with point lights but no model (see [`layer_light_section`]),
/// and for a layer whose `vertex_set` is not 0 or 1 (see
/// [`MapModel::layer_vertices`]).
#[doc(alias = "func_800BF7E0")]
pub fn update_map_lighting<W: SceneState + SceneWorld + ModelWorld + LightingWorld>(world: &mut W) {
    for layer in MapLayer::ALL {
        if let Some(grid) = world.scene().map.layer(layer).point_lights {
            let vertices = world.scene().map.layer_vertices(layer);
            let section = layer_light_section(world, layer);
            let frames = world.scene().map.layer_vertex_set_count(layer);
            world.update_map_point_lights(grid, vertices, section, frames);
        }
    }
    for layer in MapLayer::ALL {
        let record = world.scene_mut().map.layer_mut(layer);
        if let Some(mut effects) = record.vertex_effects.take() {
            let section = record.vertex_effect_section;
            world.update_vertex_effects(&mut effects, section);
            world.scene_mut().map.layer_mut(layer).vertex_effects = Some(effects);
        }
    }
}

/// F36 \[fixed, 4b\]. 0, 1 or 2, worked out once per map and kept: 1 with
/// point lights on a layer, 2 with vertex effects whose section has the
/// record 0 (the later layer and the later test win). While the state is not
/// -1 it is returned as it is, sign-extended.
#[doc(alias = "func_800BF8E4")]
pub fn map_light_state<W: SceneState + ModelWorld>(world: &mut W) -> i32 {
    if world.scene().map.light_state == -1 {
        let mut state = 0;
        for layer in MapLayer::ALL {
            let record = world.scene().map.layer(layer);
            let (lights, effects, section) = (
                record.point_lights.is_some(),
                record.vertex_effects.is_some(),
                record.vertex_effect_section,
            );
            if lights {
                state = 1;
            }
            if effects && world.vertex_effect_record_exists(section, 0) {
                state = 2;
            }
        }
        world.scene_mut().map.light_state = state;
    }
    i32::from(world.scene().map.light_state)
}

/// F37 \[fixed\]. Switches one effect of a layer: its vertex effect with the
/// id, then its mesh effect of the mesh id. No caller in the game (decomp
/// `dd255b2`).
#[doc(alias = "func_800BF99C")]
pub fn set_layer_effect_enabled<W: SceneState + SceneWorld>(
    world: &mut W,
    layer: MapLayer,
    id: i32,
    enabled: i32,
) {
    let record = world.scene_mut().map.layer_mut(layer);
    if let Some(mut effects) = record.vertex_effects.take() {
        let section = record.vertex_effect_section;
        world.set_vertex_effect_enabled(&mut effects, section, id, enabled);
        world.scene_mut().map.layer_mut(layer).vertex_effects = Some(effects);
    }
    if let Some(groups) = world.scene().map.layer(layer).mesh_groups {
        world.set_mesh_effect_enabled(groups, id, enabled);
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

    #[test]
    fn a_part_is_stored_and_raises_the_highest_part() {
        let mut selectors = PartSelectors::default();
        selectors.set(2, 20);
        assert_eq!((selectors.highest, selectors.values[1]), (2, 20));
        selectors.set(1, 10);
        assert_eq!((selectors.highest, selectors.values[0]), (2, 10));
        selectors.set(2, -5);
        assert_eq!((selectors.highest, selectors.values[1]), (2, -5));
        selectors.set(59, i32::MIN);
        assert_eq!((selectors.highest, selectors.values[58]), (59, i32::MIN));
    }

    #[test]
    #[should_panic(expected = "part selectors: the part is one of the 59 the block has room for")]
    fn part_zero_has_no_selector() {
        PartSelectors::default().set(0, 1);
    }

    #[test]
    #[should_panic(expected = "part selectors: the part is one of the 59 the block has room for")]
    fn part_sixty_has_no_selector() {
        PartSelectors::default().set(60, 1);
    }

    #[test]
    fn a_map_starts_with_light_state_zero_and_the_scene_hands_out_its_block() {
        let mut scene = Scene::default();
        assert_eq!(scene.map.light_state, 0);
        scene.map.row.map = 7;
        assert!(std::ptr::eq(scene.map_model(), &scene.map));
    }

    #[test]
    fn the_sections_byte_is_the_number_of_records() {
        let mut map = MapModel::default();
        assert_eq!(map.sections_enabled(), 0);
        map.sections.records = vec![MapSection::default(); 3];
        assert_eq!(map.sections_enabled(), 3);
        // the original keeps the count in one byte
        map.sections.records = vec![MapSection::default(); 257];
        assert_eq!(map.sections_enabled(), 1);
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
    fn the_getters_read_the_layers_fields() {
        let mut map = MapModel::default();
        map.layers[0].mesh_groups = Some(MeshGroupsRef(1));
        map.layers[1].mesh_groups = Some(MeshGroupsRef(2));
        map.layers[0].model = Some(AssetRef(3));
        map.layers[1].zone_section = Some(ModelSectionRef(4));
        map.points = Some(ModelPointsHandle(5));
        map.zones = Some(ZoneSetRef(6));
        assert_eq!(
            map.layer_mesh_groups(MapLayer::Opaque),
            Some(MeshGroupsRef(1))
        );
        assert_eq!(
            map.layer_mesh_groups(MapLayer::Translucent),
            Some(MeshGroupsRef(2))
        );
        assert_eq!(map.layer_model(MapLayer::Opaque), Some(AssetRef(3)));
        assert_eq!(map.layer_model(MapLayer::Translucent), None);
        assert_eq!(map.layer_zone_section(MapLayer::Opaque), None);
        assert_eq!(
            map.layer_zone_section(MapLayer::Translucent),
            Some(ModelSectionRef(4))
        );
        assert_eq!(map.points(), Some(ModelPointsHandle(5)));
        assert_eq!(map.zones(), Some(ZoneSetRef(6)));
    }

    #[test]
    fn a_layer_has_two_vertex_sets_with_a_second_one() {
        let mut map = MapModel::default();
        assert_eq!(map.layer_vertex_set_count(MapLayer::Opaque), 1);
        map.layers[1].vertex_sets[1] = Some(VertexBufferRef(9));
        assert_eq!(map.layer_vertex_set_count(MapLayer::Opaque), 1);
        assert_eq!(map.layer_vertex_set_count(MapLayer::Translucent), 2);
    }

    #[test]
    fn the_grid_bounds_are_the_divided_box_and_the_margins() {
        let mut map = MapModel {
            opaque_bounds: (IntVec3::new(-250, 0, 1000), IntVec3::new(999, 10, -1)),
            ..MapModel::default()
        };
        map.row.low_margin = [-1, 0, 127];
        map.row.high_margin = [1, -128, 2];
        let (mut low, mut high) = (IntVec3::default(), IntVec3::default());
        map.grid_bounds(&mut low, &mut high, 100);
        // a negative component is divided down by one more (bt_core)
        assert_eq!(low, IntVec3::new(-3 - 1, 0, 10 + 127));
        assert_eq!(high, IntVec3::new(9 + 1, 0 - 128, -1 + 2));
    }

    #[test]
    fn the_margins_are_added_as_wrapping_32_bit_sums() {
        let mut map = MapModel {
            opaque_bounds: (IntVec3::new(i32::MIN, 0, 0), IntVec3::new(i32::MAX, 0, 0)),
            ..MapModel::default()
        };
        map.row.low_margin = [-1, 0, 0];
        map.row.high_margin = [1, 0, 0];
        let (mut low, mut high) = (IntVec3::default(), IntVec3::default());
        map.grid_bounds(&mut low, &mut high, 1);
        // i32::MIN / 1 - 1 wraps in the division, then the margin is added
        assert_eq!(low.x, i32::MAX.wrapping_add(-1));
        assert_eq!(high.x, i32::MIN);
    }

    #[test]
    fn a_divisor_of_zero_stops_the_grid_bounds_with_the_corners_stored() {
        let map = MapModel {
            opaque_bounds: (IntVec3::new(1, 2, 3), IntVec3::new(4, 5, 6)),
            ..MapModel::default()
        };
        let (mut low, mut high) = (IntVec3::default(), IntVec3::default());
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            map.grid_bounds(&mut low, &mut high, 0)
        }));
        assert!(stopped.is_err());
        assert_eq!(low, IntVec3::new(1, 2, 3));
        assert_eq!(high, IntVec3::new(4, 5, 6));
    }

    #[test]
    #[should_panic(expected = "map layer: the light section of a layer without a model")]
    fn the_light_section_of_a_layer_without_a_model_panics() {
        let mut map = MapModel::default();
        map.layers[1].model = Some(AssetRef(1));
        assert_eq!(map.light_model(MapLayer::Translucent), AssetRef(1));
        map.light_model(MapLayer::Opaque);
    }

    #[test]
    fn the_floor_level_is_the_low_corners_y_rounded_as_a_float() {
        let mut map = MapModel::default();
        map.opaque_bounds.0 = IntVec3::new(0, -1234, 0);
        assert_eq!(map.floor_level(), -1234.0);
        map.opaque_bounds.0.y = 16_777_217;
        assert_eq!(map.floor_level(), 16_777_216.0);
        map.opaque_bounds.0.y = i32::MIN;
        assert_eq!(map.floor_level(), -2147483648.0);
    }

    #[test]
    fn the_boxes_are_handed_out_as_they_are() {
        let map = MapModel {
            opaque_bounds: (IntVec3::new(1, 2, 3), IntVec3::new(4, 5, 6)),
            bounds: (IntVec3::new(-1, -2, -3), IntVec3::new(-4, -5, -6)),
            ..MapModel::default()
        };
        assert_eq!(
            map.opaque_bounds(),
            (IntVec3::new(1, 2, 3), IntVec3::new(4, 5, 6))
        );
        assert_eq!(
            map.play_bounds(),
            (IntVec3::new(-1, -2, -3), IntVec3::new(-4, -5, -6))
        );
    }

    #[test]
    fn the_tint_stores_the_low_bytes() {
        let mut map = MapModel::default();
        map.set_tint(0x1FF, -1, 0x100);
        assert_eq!(map.tint, [0xFF, 0xFF, 0]);
        map.set_tint(1, 2, 3);
        assert_eq!(map.tint, [1, 2, 3]);
    }

    #[test]
    fn the_collision_flag_is_stored_only_for_a_layer_with_a_collision_list() {
        let mut map = MapModel::default();
        map.set_layer_collision_enabled(MapLayer::Opaque, 0x1FF);
        assert_eq!(map.layers[0].collision_enabled, 0);
        map.layers[0].collision = Some(ModelSectionRef(1));
        map.set_layer_collision_enabled(MapLayer::Opaque, 0x1FF);
        assert_eq!(map.layers[0].collision_enabled, 0xFF);
        map.set_layer_collision_enabled(MapLayer::Translucent, 1);
        assert_eq!(map.layers[1].collision_enabled, 0);
    }

    #[test]
    fn the_vertex_set_getter_follows_the_layers_byte() {
        let mut map = MapModel::default();
        map.layers[1].vertex_sets = [Some(VertexBufferRef(7)), None];
        assert_eq!(
            map.layer_vertices(MapLayer::Translucent),
            Some(VertexBufferRef(7))
        );
        map.layers[1].vertex_set = 1;
        assert_eq!(map.layer_vertices(MapLayer::Translucent), None);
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
