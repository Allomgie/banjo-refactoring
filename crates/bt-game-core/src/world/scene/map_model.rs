//! `world::scene::map_model` (TU `gc/mapDll.c`, overlay `gcmapDll`): the
//! map's model. A table (ROM content) gives each map its opaque and its
//! translucent model and two per-layer flags; another gives each map the
//! size of its cubes; a third gives sets of part-selector pairs. Setting
//! the model up loads both layer models, takes their collision, vertex and
//! zone sections, the zone set (for maps with the zone option), the model
//! points and the animated-texture slots, starts the map sections and
//! computes the layers' bounds. A second step lights the layers, gives them
//! vertex effects or tinted vertices, mesh groups with their mesh effects
//! and the second vertex set where the row asks. The free undoes it; a third
//! step loads the layers' textures.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_gcmapDll` | [`MapModelTables::row`] |
//! | `gcmapDll_entrypoint_0` | [`MapModelTables::has_row`] |
//! | `gcmapDll_entrypoint_1` | [`set_up_map_layers`] (phases: `light_layers`, `attach_vertex_effects`, `tint_unlit_layers`, `create_mesh_groups`, `copy_second_vertex_sets`, `link_second_vertex_sets`) |
//! | `func_8080045C_gcmapDll` | [`layer_bounds`] |
//! | `func_808005A8_gcmapDll` | [`compute_bounds`] |
//! | `func_80800668_gcmapDll` | [`apply_part_pairs`] |
//! | `gcmapDll_entrypoint_2` | [`apply_map_part_pairs`] |
//! | `gcmapDll_entrypoint_3` | [`init_map_model`] (helper `load_layer`) |
//! | `func_80800A94_gcmapDll` | [`free_layer`] |
//! | `gcmapDll_entrypoint_4` | [`free_map_model_data`] |
//! | `gcmapDll_entrypoint_5` | [`MapModelTables::cube_size`] |
//! | `gcmapDll_entrypoint_6` | [`load_map_textures`] |
//!
//! Original globals: the three tables are ROM content of the overlay
//! (`D_80800F10_gcmapDll`: 14-byte rows up to map 0; `D_80801BE8_gcmapDll`:
//! the cube sizes up to and with map -1; `D_80801B98_gcmapDll` to
//! `D_80801BD8_gcmapDll`: the pair sets); they are [`MapModelTables`], which
//! the world hands out ([`MapModelServices::map_tables`]; `Scene` has no
//! field for them). The block the functions work on is `D_801285B0`, the
//! root's [`MapModel`](super::map_layers::MapModel).
//!
//! Equivalence decisions:
//!
//! * The functions take the world through one narrow trait,
//!   [`MapModelServices`], which names every call of the leaf to another
//!   module (the plan's `MapModelWorld` alias of the wide traits would make
//!   every implementor carry about ninety methods; the real world forwards
//!   each method to the module that owns the callee).
//! * `func_8080045C_gcmapDll` tests the layer's **first vertex set** (the
//!   word at +0x10 of the layer's record) and asks its bounds; the plan's
//!   statement that it tests the collision section is wrong (asm checked).
//!   Where the layer has no vertex set the box of four maps (code literals)
//!   stands in, and for every other map the original writes nothing.
//! * `func_808005A8_gcmapDll`, for a translucent model whose layer has
//!   neither vertex set nor code box, reads two locals the callee never
//!   wrote: the port panics (G-L7-6).
//! * `gcmapDll_entrypoint_3` and `_6` copy and read the row of the map: for
//!   a map without a row the original reads through a null pointer; the port
//!   panics (G-L7-5).
//! * `gcmapDll_entrypoint_1` writes the layer's vertex-effect section only
//!   when the layer's model exists and fewer than three panes show; the
//!   test of the tint step then reads whatever the previous map left there
//!   (G-L7-7, reproduced: the section is state).
//! * `gcmapDll_entrypoint_4` hands the block's point buffer to its free
//!   whether there is one or not; the service takes the `Option`.
//! * `func_80800A94_gcmapDll` frees the second vertex set and the mesh
//!   groups but leaves their handles in the record, as the original does
//!   (`gcmapDll_entrypoint_3` and `_1` overwrite them).
//! * `gcmapDll_entrypoint_2` and `func_80800668_gcmapDll` are K&R
//!   functions that are handed the map block and do not read it; the port
//!   leaves the argument out.

use super::map_layers::VertexEffects;
use super::{MapLayer, SceneState};
use crate::actors::framework::world::{
    AssetRef, MeshGroupsRef, ModelSectionRef, PointLightGridRef, TextureBlockRef, VertexBufferRef,
    ZoneSetRef,
};
use crate::subsystems::progress::GameFlag;
use crate::world::manager::{MapId, MapOptions};
use crate::world::mesh_fx::MeshEffectHost;
use bt_assets::model::Section;
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::IntVec3;
use bt_render::model::settings::ModelPointsHandle;

use super::map_layers::MapModelRow;

/// T11 \[fixed\]. The leaf's tables (ROM content of the overlay).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapModelTables {
    /// `D_80800F10_gcmapDll`: the rows, up to the row of map 0 (not kept).
    #[doc(alias = "D_80800F10_gcmapDll")]
    pub rows: Vec<MapModelRow>,
    /// `D_80801BE8_gcmapDll`: the cube sizes, up to and with the row of
    /// map -1 (the default).
    #[doc(alias = "D_80801BE8_gcmapDll")]
    pub cube_sizes: Vec<CubeSizeRow>,
    /// `D_80801B98_gcmapDll` to `D_80801BD8_gcmapDll`, by [`PartPairSet`].
    pub part_pairs: [Vec<PartPair>; 7],
}

/// T12 \[fixed\]. A row of the cube-size table (4 bytes: two halfwords).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubeSizeRow {
    /// The map; -1 ends the table.
    pub map: i16,
    /// The cube size (the table's signed halfword).
    pub cube_size: i32,
}

/// T13 \[fixed\]. A pair for [`PartSelectors::set`](super::map_layers::PartSelectors::set).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartPair {
    /// The part.
    pub part: i16,
    /// The value of the part.
    pub value: i16,
}

/// T14 \[preferred; names (P) by the maps that use them\]. The sets of
/// part-selector pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartPairSet {
    /// `D_80801B98_gcmapDll`: two pairs.
    #[doc(alias = "D_80801B98_gcmapDll")]
    IntroCutscenes,
    /// `D_80801BA0_gcmapDll`: two pairs.
    #[doc(alias = "D_80801BA0_gcmapDll")]
    SpiralMountain,
    /// `D_80801BA8_gcmapDll`: two pairs.
    #[doc(alias = "D_80801BA8_gcmapDll")]
    HfpMumbo,
    /// `D_80801BB0_gcmapDll`: two pairs.
    #[doc(alias = "D_80801BB0_gcmapDll")]
    MumboSkulls,
    /// `D_80801BB8_gcmapDll`: four pairs.
    #[doc(alias = "D_80801BB8_gcmapDll")]
    GunChamberBroken,
    /// `D_80801BC8_gcmapDll`: four pairs.
    #[doc(alias = "D_80801BC8_gcmapDll")]
    GunChamberFixed,
    /// `D_80801BD8_gcmapDll`: four pairs.
    #[doc(alias = "D_80801BD8_gcmapDll")]
    EnergyGained,
}

impl PartPairSet {
    /// The number of pairs the set is applied with (a constant of the code).
    pub const fn pair_count(self) -> usize {
        match self {
            PartPairSet::IntroCutscenes
            | PartPairSet::SpiralMountain
            | PartPairSet::HfpMumbo
            | PartPairSet::MumboSkulls => 2,
            PartPairSet::GunChamberBroken
            | PartPairSet::GunChamberFixed
            | PartPairSet::EnergyGained => 4,
        }
    }
}

impl MapModelTables {
    /// F1 \[fixed\]. The row of `map`: the first whose map is `map`; the
    /// table ends at the row of map 0.
    #[doc(alias = "func_80800000_gcmapDll")]
    pub fn row(&self, map: MapId) -> Option<&MapModelRow> {
        self.rows
            .iter()
            .take_while(|row| row.map != 0)
            .find(|row| i32::from(row.map) == i32::from(map.0))
    }

    /// F2 \[fixed\]. Whether `map` has a row. No caller in the game (decomp
    /// `dd255b2`).
    #[doc(alias = "gcmapDll_entrypoint_0")]
    pub fn has_row(&self, map: MapId) -> bool {
        self.row(map).is_some()
    }

    /// F11 \[fixed\]. The cube size of `map`; the last row's (map -1) for a
    /// map without one.
    ///
    /// # Panics
    ///
    /// If the table has no row of map -1 and none of `map`.
    #[doc(alias = "gcmapDll_entrypoint_5")]
    pub fn cube_size(&self, map: MapId) -> i32 {
        self.cube_sizes
            .iter()
            .find(|row| row.map == -1 || i32::from(row.map) == i32::from(map.0))
            .expect("map model: the cube-size table has no default row")
            .cube_size
    }
}

/// What the leaf calls in other modules (one narrow trait, standing note
/// (12)). Each method names its original; the real world forwards it to the
/// module that owns it.
#[allow(clippy::too_many_arguments)]
pub trait MapModelServices {
    /// The overlay's tables (ROM content).
    fn map_tables(&self) -> &MapModelTables;
    /// The current map (`func_800EA05C`).
    fn current_map(&mut self) -> MapId;
    /// Whether the current map has the option (`func_800EA068`).
    fn map_has(&mut self, options: MapOptions) -> bool;
    /// A progress flag (`func_800DA298`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// The number of panes (`func_800A946C`).
    fn pane_count(&mut self) -> i32;
    /// The map's ambient colour (`func_800C87DC`).
    fn ambient_colour(&mut self) -> IntRgb;

    /// The asset of an id, loaded on a miss (`func_800D674C`).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// Adds or removes a hold on the asset just fetched (`func_800D70D0`).
    fn hold_last_asset(&mut self, hold: bool);
    /// Pins or unpins the asset just fetched (`func_800D71F4`).
    fn pin_last_asset(&mut self, pin: bool);
    /// Adds or removes a hold on the asset of an id (`func_800D70F8`).
    fn hold_asset(&mut self, id: u16, hold: bool);
    /// Pins or unpins the asset of an id (`func_800D721C`).
    fn pin_asset(&mut self, id: u16, pin: bool);
    /// Frees the cache's entry of an id (`func_800D6CEC`).
    fn free_asset(&mut self, id: u16);
    /// The animated-texture slot of the asset of an id (`func_800D731C`).
    fn texture_slot_of(&mut self, id: u16) -> u8;
    /// Marks the next asset as the map's (`func_800D5B24`).
    fn mark_map_asset(&mut self);
    /// A section of a model (`func_800B2720`, `_274C`, `_27A0`, `_27BC`,
    /// `_284C`, `_2868`).
    fn model_section(&mut self, model: AssetRef, section: Section) -> Option<ModelSectionRef>;
    /// The vertex list of a model (`func_800B2840`).
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef;
    /// The bounds of a vertex list (`func_800B2198`).
    fn vertex_bounds(&mut self, vertices: VertexBufferRef) -> (IntVec3, IntVec3);
    /// A copy of a vertex list (`func_800B2400`, with the flag 1).
    fn copy_vertex_list(&mut self, vertices: VertexBufferRef) -> Option<VertexBufferRef>;
    /// Frees a vertex list (`func_800B23E0`).
    fn free_vertex_list(&mut self, vertices: VertexBufferRef);
    /// Tints a vertex list's colours into another's (`func_800B2464`).
    fn tint_vertex_colors(
        &mut self,
        source: Option<VertexBufferRef>,
        tint: IntRgb,
        target: Option<VertexBufferRef>,
    );

    /// The lights of a map section on a vertex list (`_dblight_entrypoint_0`).
    fn prelight(&mut self, light: ModelSectionRef, vertices: Option<VertexBufferRef>, tint: IntRgb);
    /// The lights' colours of a vertex list (`_dblight_entrypoint_1`).
    fn prelight_colours(
        &mut self,
        light: ModelSectionRef,
        vertices: Option<VertexBufferRef>,
        normals: Option<ModelSectionRef>,
    );
    /// The grid of point lights (`_rtlight_entrypoint_1`).
    fn new_point_lights(
        &mut self,
        light: ModelSectionRef,
        vertices: Option<VertexBufferRef>,
        normals: Option<ModelSectionRef>,
    ) -> Option<PointLightGridRef>;
    /// Frees a grid of point lights (`_rtlight_entrypoint_0`).
    fn free_point_lights(&mut self, grid: PointLightGridRef);

    /// The mesh groups of a model asset (`_glidmake_entrypoint_5`).
    fn new_mesh_groups(&mut self, model_asset: u16) -> Option<MeshGroupsRef>;
    /// Frees mesh groups (`_glidmake_entrypoint_4`).
    fn free_mesh_groups(&mut self, groups: MeshGroupsRef);
    /// Binds mesh groups to the second vertex buffer (`_glid_entrypoint_6`).
    fn set_mesh_group_other_vertices(
        &mut self,
        groups: MeshGroupsRef,
        vertices: Option<VertexBufferRef>,
    );
    /// Makes the mesh effects of mesh groups for a host
    /// (`_idworldmake_entrypoint_0`).
    fn create_mesh_effects(&mut self, owner: MeshGroupsRef, host: MeshEffectHost);
    /// The vertex effects of a vertex-effect section (`_vpmodule_entrypoint_0`).
    fn new_vertex_effects(
        &mut self,
        section: ModelSectionRef,
        vertices: Option<VertexBufferRef>,
        tint: [i32; 3],
    ) -> Option<Box<VertexEffects>>;
    /// Frees vertex effects (`_vpmodule_entrypoint_1`).
    fn free_vertex_effects(
        &mut self,
        effects: Box<VertexEffects>,
        section: Option<ModelSectionRef>,
    );

    /// The textures of a model (`_dbtex_entrypoint_0` over `func_800B27FC`).
    fn load_model_textures(&mut self, model: AssetRef) -> Option<TextureBlockRef>;
    /// Frees a texture block (`_dbtex_entrypoint_1`).
    fn free_textures(&mut self, textures: TextureBlockRef);
    /// The zone set of a zone section (`_glzone_entrypoint_0`).
    fn new_zone_set(&mut self, section: ModelSectionRef) -> Option<ZoneSetRef>;
    /// Frees a zone set (`_glzone_entrypoint_1`).
    fn free_zone_set(&mut self, zones: ZoneSetRef);
    /// A new point buffer (`func_800DBFF8`).
    fn new_model_points(&mut self) -> ModelPointsHandle;
    /// Frees a point buffer (`func_800DBFD8`; the original passes the
    /// block's word as it is, NULL included).
    fn free_model_points(&mut self, points: Option<ModelPointsHandle>);
    /// Starts the map sections over the block (`_gcmapsects_entrypoint_15`).
    fn init_map_sections(&mut self);
    /// Frees the map sections (`_gcmapsects_entrypoint_16`).
    fn free_map_sections(&mut self);
}

/// The world the leaf's functions need.
pub trait MapModelWorld: SceneState + MapModelServices {}

impl<W: SceneState + MapModelServices> MapModelWorld for W {}

/// The maps whose box is a code literal (`func_8080045C_gcmapDll`) and the
/// maps of `gcmapDll_entrypoint_2` (header values; the names are (P)).
mod maps {
    pub const JRL_JOLLY_ROGERS_LAGOON: u16 = 0x1A7;
    pub const JRL_ATLANTIS: u16 = 0x1A8;
    pub const JRL_SEA_BOTTOM: u16 = 0x1A9;
    pub const CS_DUPLICATE_INTRO: u16 = 0x159;
    pub const CK_GUN_CHAMBER: u16 = 0x160;
}

/// The game flag `gcmapDll_entrypoint_2` tests for the gun chamber.
const GUN_CHAMBER_FIXED_FLAG: GameFlag = GameFlag(0x360);

/// The host of the mesh effects of the map's mesh groups (the constant 1 of
/// `gcmapDll_entrypoint_1`).
const MAP_HOST: MeshEffectHost = MeshEffectHost(1);

/// The panes the lights and the mesh effects need fewer than (Q-4dL7-22, P).
fn few_panes<W: MapModelServices>(world: &mut W) -> bool {
    world.pane_count() < 3
}

/// F3 \[fixed\]. A layer's bounds: its first vertex set's, else the box of
/// four maps (code literals), else none (the original writes nothing).
#[doc(alias = "func_8080045C_gcmapDll")]
pub fn layer_bounds<W: MapModelWorld>(
    world: &mut W,
    layer: MapLayer,
) -> Option<(IntVec3, IntVec3)> {
    if let Some(vertices) = world.scene().map.layer(layer).vertex_sets[0] {
        return Some(world.vertex_bounds(vertices));
    }
    match world.current_map().0 {
        maps::JRL_JOLLY_ROGERS_LAGOON => Some((
            IntVec3::new(-18000, -6000, -16000),
            IntVec3::new(3000, 12000, 15000),
        )),
        maps::JRL_ATLANTIS => Some((
            IntVec3::new(-20000, -8000, -3000),
            IntVec3::new(7000, 2000, 15000),
        )),
        maps::JRL_SEA_BOTTOM => Some((
            IntVec3::new(1000, -12000, -13000),
            IntVec3::new(17000, 0, 12000),
        )),
        maps::CS_DUPLICATE_INTRO => {
            Some((IntVec3::new(-100, -100, -100), IntVec3::new(100, 100, 100)))
        }
        _ => None,
    }
}

/// F4 \[fixed\]. The opaque layer's bounds (left as they were for a map
/// without vertex set and box) and the bounds of both layers.
///
/// # Panics
///
/// "map model: no bounds for layer 1 of map {map}" (G-L7-6): the original
/// reads two locals nothing wrote.
#[doc(alias = "func_808005A8_gcmapDll")]
pub fn compute_bounds<W: MapModelWorld>(world: &mut W) {
    if let Some(bounds) = layer_bounds(world, MapLayer::Opaque) {
        world.scene_mut().map.opaque_bounds = bounds;
    }
    let map = &mut world.scene_mut().map;
    map.bounds = map.opaque_bounds;
    if world.scene().map.layers[1].model.is_some() {
        let Some((low, high)) = layer_bounds(world, MapLayer::Translucent) else {
            let map = world.current_map();
            panic!("map model: no bounds for layer 1 of map {}", map.0);
        };
        let (bounds_low, bounds_high) = &mut world.scene_mut().map.bounds;
        for (grown, new) in [
            (&mut bounds_low.x, low.x),
            (&mut bounds_low.y, low.y),
            (&mut bounds_low.z, low.z),
        ] {
            if new < *grown {
                *grown = new;
            }
        }
        for (grown, new) in [
            (&mut bounds_high.x, high.x),
            (&mut bounds_high.y, high.y),
            (&mut bounds_high.z, high.z),
        ] {
            if *grown < new {
                *grown = new;
            }
        }
    }
}

/// F5 \[fixed\]. Sets the part selectors of a pair set, in order.
#[doc(alias = "func_80800668_gcmapDll")]
pub fn apply_part_pairs<W: SceneState + MapModelServices>(world: &mut W, set: PartPairSet) {
    for index in 0..set.pair_count() {
        let pair = world.map_tables().part_pairs[set as usize][index];
        world
            .scene_mut()
            .map
            .part_selectors
            .set(i32::from(pair.part), i32::from(pair.value));
    }
}

/// F7 \[fixed\] \[D\]. The current map's part pairs.
#[doc(alias = "gcmapDll_entrypoint_2")]
pub fn apply_map_part_pairs<W: MapModelWorld>(world: &mut W) {
    let set = match world.current_map().0 {
        0xA1..=0xA6 | 0x18B => PartPairSet::IntroCutscenes,
        0xA7 | 0xAF | 0x193 => PartPairSet::SpiralMountain,
        0xB7 | 0xD9 | 0xEF | 0x13E | 0x13F | 0x156 | 0x171 | 0x172 | 0x176 => {
            PartPairSet::MumboSkulls
        }
        0x134 => PartPairSet::HfpMumbo,
        maps::CK_GUN_CHAMBER => {
            if world.progress_flag(GUN_CHAMBER_FIXED_FLAG) {
                PartPairSet::GunChamberFixed
            } else {
                PartPairSet::GunChamberBroken
            }
        }
        0x18C => PartPairSet::GunChamberBroken,
        0x18D => PartPairSet::EnergyGained,
        0x194 | 0x195 => PartPairSet::GunChamberFixed,
        _ => return,
    };
    apply_part_pairs(world, set);
}

/// Phase 1 of F6: each layer's baked light and point lights (opaque first).
fn light_layers<W: MapModelWorld>(world: &mut W, tint: IntRgb) {
    for layer in MapLayer::ALL {
        let record = world.scene().map.layer(layer);
        let (model, vertices) = (record.model, record.vertex_sets[0]);
        let light = match model {
            Some(model) if few_panes(world) => world.model_section(model, Section::Lights),
            _ => None,
        };
        if let (Some(light), Some(model)) = (light, model) {
            world.prelight(light, vertices, tint);
            let normals = world.model_section(model, Section::VertexNormals);
            world.prelight_colours(light, vertices, normals);
        }
        let grid = match (light, model) {
            (Some(light), Some(model)) => {
                let normals = world.model_section(model, Section::VertexNormals);
                world.new_point_lights(light, vertices, normals)
            }
            _ => None,
        };
        world.scene_mut().map.layer_mut(layer).point_lights = grid;
    }
}

/// Phase 2 of F6: each layer's vertex-effect section and vertex effects. The
/// section is written only where the layer's model exists and few panes
/// show (G-L7-7).
fn attach_vertex_effects<W: MapModelWorld>(world: &mut W, tint: IntRgb) {
    for layer in MapLayer::ALL {
        let record = world.scene().map.layer(layer);
        let (model, vertices) = (record.model, record.vertex_sets[0]);
        let mut effects = None;
        if let Some(model) = model
            && few_panes(world)
        {
            let section = world.model_section(model, Section::AtOffset34);
            world.scene_mut().map.layer_mut(layer).vertex_effect_section = section;
            if let Some(section) = section {
                effects = world.new_vertex_effects(section, vertices, [tint.r, tint.g, tint.b]);
            }
        }
        world.scene_mut().map.layer_mut(layer).vertex_effects = effects;
    }
}

/// Phase 3 of F6: the layers with neither vertex-effect section nor point
/// lights get their vertices tinted.
fn tint_unlit_layers<W: MapModelWorld>(world: &mut W, tint: IntRgb) {
    for layer in MapLayer::ALL {
        let record = world.scene().map.layer(layer);
        if record.model.is_some()
            && record.vertex_effect_section.is_none()
            && record.point_lights.is_none()
        {
            let vertices = record.vertex_sets[0];
            world.tint_vertex_colors(vertices, tint, vertices);
        }
    }
}

/// Phase 4 of F6: each layer's mesh groups, and their mesh effects.
fn create_mesh_groups<W: MapModelWorld>(world: &mut W) {
    for layer in MapLayer::ALL {
        let model = world.scene().map.layer(layer).model;
        let has_groups = match model {
            Some(model) if few_panes(world) => {
                world.model_section(model, Section::VertexGroups).is_some()
            }
            _ => false,
        };
        let row = world.scene().map.row;
        let id = match layer {
            MapLayer::Opaque => row.opaque_model,
            MapLayer::Translucent => row.translucent_model,
        };
        let groups = if has_groups {
            world.new_mesh_groups(id)
        } else {
            None
        };
        world.scene_mut().map.layer_mut(layer).mesh_groups = groups;
        if let Some(groups) = groups {
            world.create_mesh_effects(groups, MAP_HOST);
        }
    }
}

/// Phase 5 of F6: the second vertex set, a copy of the first where the row
/// asks.
fn copy_second_vertex_sets<W: MapModelWorld>(world: &mut W) {
    for layer in MapLayer::ALL {
        let wanted = world.scene().map.row.second_vertex_set[layer as usize] != 0;
        let copy = match world.scene().map.layer(layer).vertex_sets[0] {
            Some(vertices) if wanted => world.copy_vertex_list(vertices),
            _ => None,
        };
        world.scene_mut().map.layer_mut(layer).vertex_sets[1] = copy;
    }
}

/// Phase 6 of F6: the mesh groups that have a second vertex set learn it.
fn link_second_vertex_sets<W: MapModelWorld>(world: &mut W) {
    for layer in MapLayer::ALL {
        let record = world.scene().map.layer(layer);
        if let (Some(groups), Some(vertices)) = (record.mesh_groups, record.vertex_sets[1]) {
            world.set_mesh_group_other_vertices(groups, Some(vertices));
        }
    }
}

/// F6 \[fixed\]. Lights the layers, gives them vertex effects or tints, mesh
/// groups and mesh effects, and the second vertex set where the row asks.
#[doc(alias = "gcmapDll_entrypoint_1")]
pub fn set_up_map_layers<W: MapModelWorld>(world: &mut W) {
    let tint = world.ambient_colour();
    light_layers(world, tint);
    attach_vertex_effects(world, tint);
    tint_unlit_layers(world, tint);
    create_mesh_groups(world);
    copy_second_vertex_sets(world);
    link_second_vertex_sets(world);
}

/// The per-layer loads of F8: the model, its collision, vertex and zone
/// sections, the hold and the pin on it; the opaque layer also makes the
/// map's zone set.
fn load_layer<W: MapModelWorld>(world: &mut W, layer: MapLayer, id: u16, map: MapId) {
    if id == 0 {
        let record = world.scene_mut().map.layer_mut(layer);
        record.model = None;
        record.collision = None;
        record.vertex_sets[0] = None;
        record.zone_section = None;
        return;
    }
    let model = world
        .cached_asset(id)
        .unwrap_or_else(|| panic!("map model: asset {id} of map {} is not available", map.0));
    world.hold_last_asset(true);
    world.pin_last_asset(true);
    let collision = world.model_section(model, Section::Collision);
    let vertices = world.model_vertices(model);
    let zone_section = world.model_section(model, Section::AtOffset20);
    let record = world.scene_mut().map.layer_mut(layer);
    record.model = Some(model);
    record.collision = collision;
    record.vertex_sets[0] = Some(vertices);
    record.zone_section = zone_section;
    if layer == MapLayer::Opaque
        && let Some(section) = zone_section
        && world.map_has(MapOptions::ZONES)
    {
        let zones = world.new_zone_set(section);
        world.scene_mut().map.zones = zones;
    }
}

/// F8 \[fixed\]. Sets the map model up for the current map.
///
/// # Panics
///
/// "map model: map {map} has no row" (G-L7-5), and as [`compute_bounds`].
#[doc(alias = "gcmapDll_entrypoint_3")]
pub fn init_map_model<W: MapModelWorld>(world: &mut W) {
    {
        let map = &mut world.scene_mut().map;
        map.part_selectors = Default::default();
        map.part_selectors.set(1, 0);
    }
    apply_map_part_pairs(world);
    {
        let map = &mut world.scene_mut().map;
        map.tint = [0xFF; 3];
        map.zones = None;
    }
    let current = world.current_map();
    let row = *world
        .map_tables()
        .row(current)
        .unwrap_or_else(|| panic!("map model: map {} has no row", current.0));
    {
        let map = &mut world.scene_mut().map;
        map.row = row;
        map.layers[1].vertex_set = 0;
        map.layers[0].vertex_set = 0;
        map.layers[1].vertex_sets[1] = None;
        map.layers[0].vertex_sets[1] = None;
    }
    load_layer(world, MapLayer::Opaque, row.opaque_model, current);
    world.scene_mut().map.last_hit_model = None;
    load_layer(world, MapLayer::Translucent, row.translucent_model, current);
    let points = world.new_model_points();
    world.scene_mut().map.points = Some(points);
    for (layer, id) in [
        (MapLayer::Opaque, row.opaque_model),
        (MapLayer::Translucent, row.translucent_model),
    ] {
        let slot = match world.scene().map.layer(layer).model {
            Some(_) => world.texture_slot_of(id),
            None => 0,
        };
        world.scene_mut().map.layer_mut(layer).anim_texture_slot = slot;
    }
    for layer in MapLayer::ALL {
        let record = world.scene_mut().map.layer_mut(layer);
        record.collision_enabled = u8::from(record.collision.is_some());
    }
    world.init_map_sections();
    compute_bounds(world);
    for layer in MapLayer::ALL {
        world.scene_mut().map.layer_mut(layer).visible = 1;
    }
}

/// F9 \[fixed\]. Frees what a layer holds (the second vertex set's and the
/// mesh groups' handles stay, as in the original).
#[doc(alias = "func_80800A94_gcmapDll")]
pub fn free_layer<W: MapModelWorld>(world: &mut W, layer: MapLayer) {
    if let Some(textures) = world.scene_mut().map.layer_mut(layer).textures.take() {
        world.free_textures(textures);
    }
    let record = world.scene().map.layer(layer);
    let (second, groups) = (record.vertex_sets[1], record.mesh_groups);
    if let Some(vertices) = second {
        world.free_vertex_list(vertices);
    }
    if let Some(groups) = groups {
        world.free_mesh_groups(groups);
    }
    if let Some(grid) = world.scene_mut().map.layer_mut(layer).point_lights.take() {
        world.free_point_lights(grid);
    }
    let record = world.scene_mut().map.layer_mut(layer);
    let (effects, section) = (record.vertex_effects.take(), record.vertex_effect_section);
    if let Some(effects) = effects {
        world.free_vertex_effects(effects, section);
    }
}

/// F10 \[fixed\]. Frees the map model.
#[doc(alias = "gcmapDll_entrypoint_4")]
pub fn free_map_model_data<W: MapModelWorld>(world: &mut W) {
    for layer in MapLayer::ALL {
        free_layer(world, layer);
    }
    let row = world.scene().map.row;
    for (layer, id) in [
        (MapLayer::Opaque, row.opaque_model),
        (MapLayer::Translucent, row.translucent_model),
    ] {
        if world.scene().map.layer(layer).model.is_some() {
            world.hold_asset(id, false);
            world.pin_asset(id, false);
            world.free_asset(id);
            world.scene_mut().map.layer_mut(layer).model = None;
        }
    }
    if let Some(zones) = world.scene().map.zones {
        world.free_zone_set(zones);
    }
    let points = world.scene().map.points;
    world.free_model_points(points);
    if world.scene().map.sections_enabled() != 0 {
        world.free_map_sections();
    }
}

/// F12 \[fixed\]. Loads the layers' textures of `map`.
///
/// # Panics
///
/// "map model: map {map} has no row" (G-L7-5).
#[doc(alias = "gcmapDll_entrypoint_6")]
pub fn load_map_textures<W: MapModelWorld>(world: &mut W, map: MapId) {
    let row = *world
        .map_tables()
        .row(map)
        .unwrap_or_else(|| panic!("map model: map {} has no row", map.0));
    for (layer, id) in [
        (MapLayer::Opaque, row.opaque_model),
        (MapLayer::Translucent, row.translucent_model),
    ] {
        if id != 0 {
            world.mark_map_asset();
            let model = world.cached_asset(id).unwrap_or_else(|| {
                panic!("map model: asset {id} of map {} is not available", map.0)
            });
            let textures = world.load_model_textures(model);
            world.scene_mut().map.layer_mut(layer).textures = textures;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::scene::Scene;
    use std::collections::BTreeSet;

    /// A world that records every service call and answers from small
    /// tables of the test: the tables' values are the test's own, not the
    /// overlay's.
    #[derive(Default)]
    struct Rec {
        scene: Scene,
        tables: MapModelTables,
        log: Vec<String>,
        map: u16,
        panes: i32,
        zones_option: bool,
        flag: bool,
        ambient: [i32; 3],
        /// (model token, section) pairs the models have.
        present: BTreeSet<(u32, u32)>,
        /// Models whose vertex list is asked for bounds: low = token, high = 2 * token.
        no_groups: bool,
        no_lights: bool,
        no_effects: bool,
        no_copy: bool,
        no_zones: bool,
        no_textures: bool,
        no_asset: bool,
    }

    impl SceneState for Rec {
        fn scene(&self) -> &Scene {
            &self.scene
        }
        fn scene_mut(&mut self) -> &mut Scene {
            &mut self.scene
        }
    }

    fn section_number(section: Section) -> u32 {
        section.header_offset() as u32
    }

    impl MapModelServices for Rec {
        fn map_tables(&self) -> &MapModelTables {
            &self.tables
        }
        fn current_map(&mut self) -> MapId {
            self.log.push("current_map".into());
            MapId(self.map)
        }
        fn map_has(&mut self, options: MapOptions) -> bool {
            self.log.push(format!("map_has({:#x})", options.0));
            self.zones_option
        }
        fn progress_flag(&mut self, flag: GameFlag) -> bool {
            self.log.push(format!("progress_flag({:#x})", flag.0));
            self.flag
        }
        fn pane_count(&mut self) -> i32 {
            self.log.push("pane_count".into());
            self.panes
        }
        fn ambient_colour(&mut self) -> IntRgb {
            self.log.push("ambient_colour".into());
            IntRgb {
                r: self.ambient[0],
                g: self.ambient[1],
                b: self.ambient[2],
            }
        }
        fn cached_asset(&mut self, id: u16) -> Option<AssetRef> {
            self.log.push(format!("cached_asset({id})"));
            (!self.no_asset).then_some(AssetRef(1000 + u32::from(id)))
        }
        fn hold_last_asset(&mut self, hold: bool) {
            self.log.push(format!("hold_last_asset({hold})"));
        }
        fn pin_last_asset(&mut self, pin: bool) {
            self.log.push(format!("pin_last_asset({pin})"));
        }
        fn hold_asset(&mut self, id: u16, hold: bool) {
            self.log.push(format!("hold_asset({id},{hold})"));
        }
        fn pin_asset(&mut self, id: u16, pin: bool) {
            self.log.push(format!("pin_asset({id},{pin})"));
        }
        fn free_asset(&mut self, id: u16) {
            self.log.push(format!("free_asset({id})"));
        }
        fn texture_slot_of(&mut self, id: u16) -> u8 {
            self.log.push(format!("texture_slot_of({id})"));
            (id % 200) as u8 + 1
        }
        fn mark_map_asset(&mut self) {
            self.log.push("mark_map_asset".into());
        }
        fn model_section(&mut self, model: AssetRef, section: Section) -> Option<ModelSectionRef> {
            self.log.push(format!(
                "model_section({},{})",
                model.0,
                section_number(section)
            ));
            self.present
                .contains(&(model.0, section_number(section)))
                .then_some(ModelSectionRef(model.0 * 100 + section_number(section)))
        }
        fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef {
            self.log.push(format!("model_vertices({})", model.0));
            VertexBufferRef(model.0 + 1)
        }
        fn vertex_bounds(&mut self, vertices: VertexBufferRef) -> (IntVec3, IntVec3) {
            self.log.push(format!("vertex_bounds({})", vertices.0));
            let n = vertices.0 as i32;
            (
                IntVec3::new(-n, -2 * n, -3 * n),
                IntVec3::new(n, 2 * n, 3 * n),
            )
        }
        fn copy_vertex_list(&mut self, vertices: VertexBufferRef) -> Option<VertexBufferRef> {
            self.log.push(format!("copy_vertex_list({})", vertices.0));
            (!self.no_copy).then_some(VertexBufferRef(vertices.0 + 5000))
        }
        fn free_vertex_list(&mut self, vertices: VertexBufferRef) {
            self.log.push(format!("free_vertex_list({})", vertices.0));
        }
        fn tint_vertex_colors(
            &mut self,
            source: Option<VertexBufferRef>,
            tint: IntRgb,
            target: Option<VertexBufferRef>,
        ) {
            self.log.push(format!(
                "tint_vertex_colors({:?},{},{},{},{:?})",
                source.map(|v| v.0),
                tint.r,
                tint.g,
                tint.b,
                target.map(|v| v.0)
            ));
        }
        fn prelight(
            &mut self,
            light: ModelSectionRef,
            vertices: Option<VertexBufferRef>,
            tint: IntRgb,
        ) {
            self.log.push(format!(
                "prelight({},{:?},{},{},{})",
                light.0,
                vertices.map(|v| v.0),
                tint.r,
                tint.g,
                tint.b
            ));
        }
        fn prelight_colours(
            &mut self,
            light: ModelSectionRef,
            vertices: Option<VertexBufferRef>,
            normals: Option<ModelSectionRef>,
        ) {
            self.log.push(format!(
                "prelight_colours({},{:?},{:?})",
                light.0,
                vertices.map(|v| v.0),
                normals.map(|n| n.0)
            ));
        }
        fn new_point_lights(
            &mut self,
            light: ModelSectionRef,
            vertices: Option<VertexBufferRef>,
            normals: Option<ModelSectionRef>,
        ) -> Option<PointLightGridRef> {
            self.log.push(format!(
                "new_point_lights({},{:?},{:?})",
                light.0,
                vertices.map(|v| v.0),
                normals.map(|n| n.0)
            ));
            (!self.no_lights).then_some(PointLightGridRef(light.0 + 1))
        }
        fn free_point_lights(&mut self, grid: PointLightGridRef) {
            self.log.push(format!("free_point_lights({})", grid.0));
        }
        fn new_mesh_groups(&mut self, model_asset: u16) -> Option<MeshGroupsRef> {
            self.log.push(format!("new_mesh_groups({model_asset})"));
            (!self.no_groups).then_some(MeshGroupsRef(7000 + u32::from(model_asset)))
        }
        fn free_mesh_groups(&mut self, groups: MeshGroupsRef) {
            self.log.push(format!("free_mesh_groups({})", groups.0));
        }
        fn set_mesh_group_other_vertices(
            &mut self,
            groups: MeshGroupsRef,
            vertices: Option<VertexBufferRef>,
        ) {
            self.log.push(format!(
                "set_mesh_group_other_vertices({},{:?})",
                groups.0,
                vertices.map(|v| v.0)
            ));
        }
        fn create_mesh_effects(&mut self, owner: MeshGroupsRef, host: MeshEffectHost) {
            self.log
                .push(format!("create_mesh_effects({},{})", owner.0, host.0));
        }
        fn new_vertex_effects(
            &mut self,
            section: ModelSectionRef,
            vertices: Option<VertexBufferRef>,
            tint: [i32; 3],
        ) -> Option<Box<VertexEffects>> {
            self.log.push(format!(
                "new_vertex_effects({},{:?},{:?})",
                section.0,
                vertices.map(|v| v.0),
                tint
            ));
            (!self.no_effects).then(Box::default)
        }
        fn free_vertex_effects(
            &mut self,
            _effects: Box<VertexEffects>,
            section: Option<ModelSectionRef>,
        ) {
            self.log
                .push(format!("free_vertex_effects({:?})", section.map(|s| s.0)));
        }
        fn load_model_textures(&mut self, model: AssetRef) -> Option<TextureBlockRef> {
            self.log.push(format!("load_model_textures({})", model.0));
            (!self.no_textures).then_some(TextureBlockRef(model.0 + 9000))
        }
        fn free_textures(&mut self, textures: TextureBlockRef) {
            self.log.push(format!("free_textures({})", textures.0));
        }
        fn new_zone_set(&mut self, section: ModelSectionRef) -> Option<ZoneSetRef> {
            self.log.push(format!("new_zone_set({})", section.0));
            (!self.no_zones).then_some(ZoneSetRef(section.0 + 1))
        }
        fn free_zone_set(&mut self, zones: ZoneSetRef) {
            self.log.push(format!("free_zone_set({})", zones.0));
        }
        fn new_model_points(&mut self) -> ModelPointsHandle {
            self.log.push("new_model_points".into());
            ModelPointsHandle(77)
        }
        fn free_model_points(&mut self, points: Option<ModelPointsHandle>) {
            self.log
                .push(format!("free_model_points({:?})", points.map(|p| p.0)));
        }
        fn init_map_sections(&mut self) {
            self.log.push("init_map_sections".into());
        }
        fn free_map_sections(&mut self) {
            self.log.push("free_map_sections".into());
        }
    }

    fn row(map: i16, opaque: u16, translucent: u16) -> MapModelRow {
        MapModelRow {
            map,
            opaque_model: opaque,
            translucent_model: translucent,
            low_margin: [1, 2, 3],
            high_margin: [4, 5, 6],
            second_vertex_set: [0, 0],
        }
    }

    /// A world with the test's own tables: rows for maps 5 and 6, then the
    /// end; cube sizes; every pair set holds pairs numbered by the set.
    fn fresh() -> Rec {
        let mut world = Rec {
            panes: 1,
            ambient: [11, 22, 33],
            ..Rec::default()
        };
        world.tables.rows = vec![
            row(5, 40, 41),
            row(6, 42, 0),
            row(0, 99, 99),
            row(7, 43, 44),
        ];
        world.tables.cube_sizes = vec![
            CubeSizeRow {
                map: 5,
                cube_size: 500,
            },
            CubeSizeRow {
                map: 6,
                cube_size: -600,
            },
            CubeSizeRow {
                map: -1,
                cube_size: 1234,
            },
            CubeSizeRow {
                map: 7,
                cube_size: 777,
            },
        ];
        for set in [
            PartPairSet::IntroCutscenes,
            PartPairSet::SpiralMountain,
            PartPairSet::HfpMumbo,
            PartPairSet::MumboSkulls,
            PartPairSet::GunChamberBroken,
            PartPairSet::GunChamberFixed,
            PartPairSet::EnergyGained,
        ] {
            let n = set as i16;
            world.tables.part_pairs[set as usize] = (0..set.pair_count() as i16)
                .map(|i| PartPair {
                    part: 8 * n + i + 1,
                    value: 100 * n + i,
                })
                .collect();
        }
        world
    }

    fn with(world: &mut Rec, model: u32, sections: &[Section]) {
        for section in sections {
            world.present.insert((model, section_number(*section)));
        }
    }

    fn take(world: &mut Rec) -> Vec<String> {
        std::mem::take(&mut world.log)
    }

    #[test]
    fn a_row_is_the_first_of_its_map_before_the_end() {
        let mut tables = fresh().tables;
        tables.rows.insert(1, row(5, 1, 2));
        assert_eq!(tables.row(MapId(5)).unwrap().opaque_model, 40);
        assert_eq!(tables.row(MapId(6)).unwrap().opaque_model, 42);
        // the row of map 0 ends the table: map 7 lies behind it
        assert_eq!(tables.row(MapId(7)), None);
        assert_eq!(tables.row(MapId(0)), None);
        assert!(tables.has_row(MapId(6)));
        assert!(!tables.has_row(MapId(7)));
        assert!(!tables.has_row(MapId(8)));
    }

    #[test]
    fn a_cube_size_is_the_maps_or_the_default_rows() {
        let tables = fresh().tables;
        assert_eq!(tables.cube_size(MapId(5)), 500);
        assert_eq!(tables.cube_size(MapId(6)), -600);
        // the default row (map -1) ends the table: map 7 lies behind it
        assert_eq!(tables.cube_size(MapId(7)), 1234);
        assert_eq!(tables.cube_size(MapId(100)), 1234);
        assert_eq!(tables.cube_size(MapId(0)), 1234);
    }

    #[test]
    #[should_panic(expected = "no default row")]
    fn a_table_without_the_default_row_panics() {
        let tables = MapModelTables {
            cube_sizes: vec![CubeSizeRow {
                map: 5,
                cube_size: 1,
            }],
            ..MapModelTables::default()
        };
        tables.cube_size(MapId(6));
    }

    #[test]
    fn a_layers_bounds_are_its_first_vertex_sets() {
        let mut world = fresh();
        world.scene.map.layers[1].vertex_sets[0] = Some(VertexBufferRef(9));
        world.scene.map.layers[1].vertex_sets[1] = Some(VertexBufferRef(4));
        world.map = 0x1A7;
        let got = layer_bounds(&mut world, MapLayer::Translucent).unwrap();
        assert_eq!(got.0, IntVec3::new(-9, -18, -27));
        assert_eq!(got.1, IntVec3::new(9, 18, 27));
        assert_eq!(take(&mut world), ["vertex_bounds(9)"]);
        // only the second set: none (and the map's box stands in)
        world.scene.map.layers[1].vertex_sets[0] = None;
        assert!(layer_bounds(&mut world, MapLayer::Translucent).is_some());
        world.map = 1;
        assert_eq!(layer_bounds(&mut world, MapLayer::Translucent), None);
    }

    #[test]
    fn four_maps_have_a_code_box() {
        let boxes = [
            (0x1A7, (-18000, -6000, -16000), (3000, 12000, 15000)),
            (0x1A8, (-20000, -8000, -3000), (7000, 2000, 15000)),
            (0x1A9, (1000, -12000, -13000), (17000, 0, 12000)),
            (0x159, (-100, -100, -100), (100, 100, 100)),
        ];
        let mut world = fresh();
        for (map, low, high) in boxes {
            world.map = map;
            for layer in MapLayer::ALL {
                let (l, h) = layer_bounds(&mut world, layer).expect("a box");
                assert_eq!((l.x, l.y, l.z), low, "map {map:#x}");
                assert_eq!((h.x, h.y, h.z), high, "map {map:#x}");
            }
        }
        for map in [0, 0x158, 0x15A, 0x1A6, 0x1AA] {
            world.map = map;
            assert_eq!(layer_bounds(&mut world, MapLayer::Opaque), None);
        }
    }

    #[test]
    fn the_bounds_of_both_layers_grow_the_opaque_ones_per_axis() {
        let mut world = fresh();
        let map = &mut world.scene.map;
        map.layers[0].vertex_sets[0] = Some(VertexBufferRef(10));
        map.layers[1].model = Some(AssetRef(1));
        // layer 1's box (-n, -2n, -3n) .. (n, 2n, 3n) for n = 20: wider on x, narrower on y, mixed on z
        map.layers[1].vertex_sets[0] = Some(VertexBufferRef(20));
        compute_bounds(&mut world);
        let map = &world.scene.map;
        assert_eq!(map.opaque_bounds.0, IntVec3::new(-10, -20, -30));
        assert_eq!(map.opaque_bounds.1, IntVec3::new(10, 20, 30));
        assert_eq!(map.bounds.0, IntVec3::new(-20, -40, -60));
        assert_eq!(map.bounds.1, IntVec3::new(20, 40, 60));
        assert_eq!(take(&mut world), ["vertex_bounds(10)", "vertex_bounds(20)"]);
        // a narrower second layer leaves the opaque layer's box
        world.scene.map.layers[1].vertex_sets[0] = Some(VertexBufferRef(3));
        compute_bounds(&mut world);
        assert_eq!(world.scene.map.bounds, world.scene.map.opaque_bounds);
        // each side on its own: only the low corner, only the high corner
        world.scene.map.layers[0].vertex_sets[0] = Some(VertexBufferRef(10));
        world.scene.map.layers[1].vertex_sets[0] = Some(VertexBufferRef(10));
        world.scene.map.opaque_bounds = Default::default();
        compute_bounds(&mut world);
        assert_eq!(world.scene.map.bounds.0, IntVec3::new(-10, -20, -30));
        assert_eq!(world.scene.map.bounds.1, IntVec3::new(10, 20, 30));
    }

    #[test]
    fn a_layer_without_bounds_keeps_the_old_opaque_box() {
        let mut world = fresh();
        world.scene.map.opaque_bounds = (IntVec3::new(1, 2, 3), IntVec3::new(4, 5, 6));
        world.map = 1;
        compute_bounds(&mut world);
        assert_eq!(
            world.scene.map.opaque_bounds,
            (IntVec3::new(1, 2, 3), IntVec3::new(4, 5, 6))
        );
        assert_eq!(world.scene.map.bounds, world.scene.map.opaque_bounds);
        // with the map's box and no translucent model: the box, no second query
        world.map = 0x159;
        compute_bounds(&mut world);
        assert_eq!(world.scene.map.opaque_bounds.1, IntVec3::new(100, 100, 100));
        assert_eq!(world.scene.map.bounds, world.scene.map.opaque_bounds);
    }

    #[test]
    #[should_panic(expected = "map model: no bounds for layer 1 of map 9")]
    fn a_translucent_layer_without_bounds_panics() {
        let mut world = fresh();
        world.map = 9;
        world.scene.map.layers[1].model = Some(AssetRef(1));
        compute_bounds(&mut world);
    }

    #[test]
    fn a_pair_set_sets_its_pairs_in_order() {
        let mut world = fresh();
        apply_part_pairs(&mut world, PartPairSet::MumboSkulls);
        let selectors = world.scene.map.part_selectors;
        // set 3 holds parts 25 and 26 with values 300 and 301
        assert_eq!(selectors.highest, 26);
        assert_eq!(selectors.values[24], 300);
        assert_eq!(selectors.values[25], 301);
        assert_eq!(selectors.values.iter().filter(|v| **v != 0).count(), 2);
        apply_part_pairs(&mut world, PartPairSet::GunChamberBroken);
        let selectors = world.scene.map.part_selectors;
        // set 4 holds four pairs: parts 33 to 36
        assert_eq!(selectors.highest, 36);
        assert_eq!(&selectors.values[32..36], &[400, 401, 402, 403]);
    }

    #[test]
    fn each_map_takes_its_pair_set() {
        let sets = [
            (
                vec![0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0x18B],
                PartPairSet::IntroCutscenes,
            ),
            (vec![0xA7, 0xAF, 0x193], PartPairSet::SpiralMountain),
            (
                vec![0xB7, 0xD9, 0xEF, 0x13E, 0x13F, 0x156, 0x171, 0x172, 0x176],
                PartPairSet::MumboSkulls,
            ),
            (vec![0x134], PartPairSet::HfpMumbo),
            (vec![0x18C], PartPairSet::GunChamberBroken),
            (vec![0x18D], PartPairSet::EnergyGained),
            (vec![0x194, 0x195], PartPairSet::GunChamberFixed),
        ];
        for (maps, set) in sets {
            for map in maps {
                let mut world = fresh();
                world.map = map;
                apply_map_part_pairs(&mut world);
                let mut expected = fresh();
                apply_part_pairs(&mut expected, set);
                assert_eq!(
                    world.scene.map.part_selectors, expected.scene.map.part_selectors,
                    "map {map:#x}"
                );
                assert_eq!(take(&mut world), ["current_map"]);
            }
        }
        for map in [0, 1, 0xA0, 0xA8, 0x135, 0x161, 0x18E, 0x196] {
            let mut world = fresh();
            world.map = map;
            apply_map_part_pairs(&mut world);
            assert_eq!(
                world.scene.map.part_selectors,
                Default::default(),
                "map {map:#x}"
            );
        }
    }

    #[test]
    fn the_gun_chamber_takes_its_set_by_the_flag() {
        for (flag, set) in [
            (false, PartPairSet::GunChamberBroken),
            (true, PartPairSet::GunChamberFixed),
        ] {
            let mut world = fresh();
            world.map = 0x160;
            world.flag = flag;
            apply_map_part_pairs(&mut world);
            let mut expected = Rec {
                tables: world.tables.clone(),
                ..Rec::default()
            };
            apply_part_pairs(&mut expected, set);
            assert_eq!(
                world.scene.map.part_selectors,
                expected.scene.map.part_selectors
            );
            assert_eq!(take(&mut world), ["current_map", "progress_flag(0x360)"]);
        }
    }

    /// A map with both layers' models, vertices and the sections asked for.
    fn lit_world() -> Rec {
        let mut world = fresh();
        world.map = 5;
        let map = &mut world.scene.map;
        map.layers[0].model = Some(AssetRef(10));
        map.layers[0].vertex_sets[0] = Some(VertexBufferRef(11));
        map.layers[1].model = Some(AssetRef(20));
        map.layers[1].vertex_sets[0] = Some(VertexBufferRef(21));
        map.row = row(5, 40, 41);
        world
    }

    #[test]
    fn layers_without_lights_or_effects_get_tinted_vertices() {
        let mut world = lit_world();
        set_up_map_layers(&mut world);
        assert_eq!(
            take(&mut world),
            [
                "ambient_colour",
                "pane_count",
                "model_section(10,48)",
                "pane_count",
                "model_section(20,48)",
                "pane_count",
                "model_section(10,52)",
                "pane_count",
                "model_section(20,52)",
                "tint_vertex_colors(Some(11),11,22,33,Some(11))",
                "tint_vertex_colors(Some(21),11,22,33,Some(21))",
                "pane_count",
                "model_section(10,36)",
                "pane_count",
                "model_section(20,36)",
            ]
        );
    }

    #[test]
    fn each_layer_is_lit_on_its_own() {
        let mut world = lit_world();
        // layer 0 has a light section, layer 1 has none
        with(&mut world, 10, &[Section::Lights, Section::VertexNormals]);
        set_up_map_layers(&mut world);
        let log = take(&mut world);
        let light = 10 * 100 + 48;
        let normals = 10 * 100 + 56;
        assert!(
            log.contains(&format!("prelight({light},Some(11),11,22,33)")),
            "{log:?}"
        );
        assert!(log.contains(&format!(
            "prelight_colours({light},Some(11),Some({normals}))"
        )));
        assert!(log.contains(&format!(
            "new_point_lights({light},Some(11),Some({normals}))"
        )));
        assert_eq!(
            world.scene.map.layers[0].point_lights,
            Some(PointLightGridRef(light + 1))
        );
        assert_eq!(world.scene.map.layers[1].point_lights, None);
        // only the unlit layer is tinted
        assert!(
            !log.iter()
                .any(|l| l.starts_with("tint_vertex_colors(Some(11)"))
        );
        assert!(log.contains(&"tint_vertex_colors(Some(21),11,22,33,Some(21))".to_string()));
        // the light's calls come in the original's order
        let order: Vec<_> = log
            .iter()
            .filter(|l| l.starts_with("prelight") || l.starts_with("new_point"))
            .map(|l| l.split('(').next().unwrap())
            .collect();
        assert_eq!(order, ["prelight", "prelight_colours", "new_point_lights"]);
    }

    #[test]
    fn a_light_whose_grid_is_not_made_leaves_the_layer_to_the_tint() {
        let mut world = lit_world();
        with(&mut world, 10, &[Section::Lights]);
        world.no_lights = true;
        set_up_map_layers(&mut world);
        assert_eq!(world.scene.map.layers[0].point_lights, None);
        assert!(
            take(&mut world)
                .contains(&"tint_vertex_colors(Some(11),11,22,33,Some(11))".to_string())
        );
    }

    #[test]
    fn three_panes_switch_the_lights_the_effects_and_the_mesh_groups_off() {
        let mut world = lit_world();
        with(
            &mut world,
            10,
            &[Section::Lights, Section::AtOffset34, Section::VertexGroups],
        );
        with(
            &mut world,
            20,
            &[Section::Lights, Section::AtOffset34, Section::VertexGroups],
        );
        world.panes = 3;
        world.scene.map.layers[0].mesh_groups = Some(MeshGroupsRef(1));
        set_up_map_layers(&mut world);
        let log = take(&mut world);
        assert!(
            !log.iter().any(|l| l.starts_with("model_section")),
            "{log:?}"
        );
        assert!(
            !log.iter()
                .any(|l| l.starts_with("new_") || l.starts_with("prelight"))
        );
        // the tint step runs for both layers; the mesh groups are gone
        assert_eq!(
            log.iter()
                .filter(|l| l.starts_with("tint_vertex_colors"))
                .count(),
            2
        );
        assert_eq!(world.scene.map.layers[0].mesh_groups, None);
        // two panes: everything asked
        let mut world = lit_world();
        with(&mut world, 10, &[Section::Lights]);
        world.panes = 2;
        set_up_map_layers(&mut world);
        assert!(take(&mut world).iter().any(|l| l.starts_with("prelight")));
        // a pane count of 4 is no better than 3
        let mut world = lit_world();
        with(&mut world, 10, &[Section::Lights]);
        world.panes = 4;
        set_up_map_layers(&mut world);
        assert!(!take(&mut world).iter().any(|l| l.starts_with("prelight")));
    }

    #[test]
    fn the_panes_are_not_asked_for_a_layer_without_a_model() {
        let mut world = lit_world();
        world.scene.map.layers[1].model = None;
        set_up_map_layers(&mut world);
        let log = take(&mut world);
        assert_eq!(log.iter().filter(|l| *l == "pane_count").count(), 3);
        assert!(!log.iter().any(|l| l.contains("model_section(20")));
        // and no tint for it
        assert_eq!(
            log.iter()
                .filter(|l| l.starts_with("tint_vertex_colors"))
                .count(),
            1
        );
    }

    #[test]
    fn vertex_effects_are_made_per_layer_from_the_layers_section() {
        let mut world = lit_world();
        with(&mut world, 20, &[Section::AtOffset34]);
        set_up_map_layers(&mut world);
        let log = take(&mut world);
        assert!(
            log.contains(&"new_vertex_effects(2052,Some(21),[11, 22, 33])".to_string()),
            "{log:?}"
        );
        assert_eq!(
            log.iter()
                .filter(|l| l.starts_with("new_vertex_effects"))
                .count(),
            1
        );
        let map = &world.scene.map;
        assert_eq!(map.layers[0].vertex_effect_section, None);
        assert_eq!(
            map.layers[1].vertex_effect_section,
            Some(ModelSectionRef(2052))
        );
        assert!(map.layers[0].vertex_effects.is_none());
        assert!(map.layers[1].vertex_effects.is_some());
        // a layer with effects is not tinted; the other is
        assert_eq!(
            log.iter()
                .filter(|l| l.starts_with("tint_vertex_colors"))
                .count(),
            1
        );
        assert!(log.contains(&"tint_vertex_colors(Some(11),11,22,33,Some(11))".to_string()));
    }

    #[test]
    fn effects_that_are_not_made_leave_the_section_and_no_tint() {
        let mut world = lit_world();
        with(&mut world, 10, &[Section::AtOffset34]);
        world.no_effects = true;
        set_up_map_layers(&mut world);
        // the section is set although the layer has no effects (the tint tests the section)
        assert_eq!(
            world.scene.map.layers[0].vertex_effect_section,
            Some(ModelSectionRef(1052))
        );
        assert!(world.scene.map.layers[0].vertex_effects.is_none());
        assert!(
            !take(&mut world)
                .iter()
                .any(|l| l.starts_with("tint_vertex_colors(Some(11)"))
        );
    }

    #[test]
    fn many_panes_leave_the_previous_maps_effect_section_and_clear_the_effects() {
        // G-L7-7
        let mut world = lit_world();
        world.panes = 3;
        let map = &mut world.scene.map;
        map.layers[0].vertex_effect_section = Some(ModelSectionRef(5));
        map.layers[0].vertex_effects = Some(Box::default());
        set_up_map_layers(&mut world);
        let map = &world.scene.map;
        assert_eq!(
            map.layers[0].vertex_effect_section,
            Some(ModelSectionRef(5))
        );
        assert!(map.layers[0].vertex_effects.is_none());
        // the stale section keeps layer 0 from the tint; layer 1 is tinted
        let log = take(&mut world);
        assert_eq!(
            log.iter()
                .filter(|l| l.starts_with("tint_vertex_colors"))
                .count(),
            1
        );
        assert!(log.contains(&"tint_vertex_colors(Some(21),11,22,33,Some(21))".to_string()));
        // a layer without a model keeps its section too
        let mut world = lit_world();
        world.scene.map.layers[1].model = None;
        world.scene.map.layers[1].vertex_effect_section = Some(ModelSectionRef(6));
        set_up_map_layers(&mut world);
        assert_eq!(
            world.scene.map.layers[1].vertex_effect_section,
            Some(ModelSectionRef(6))
        );
    }

    #[test]
    fn mesh_groups_come_from_the_rows_ids_with_their_effects() {
        let mut world = lit_world();
        with(&mut world, 10, &[Section::VertexGroups]);
        with(&mut world, 20, &[Section::VertexGroups]);
        set_up_map_layers(&mut world);
        let log = take(&mut world);
        let tail: Vec<_> = log
            .iter()
            .filter(|l| l.starts_with("new_mesh") || l.starts_with("create_mesh"))
            .collect();
        assert_eq!(
            tail,
            [
                "new_mesh_groups(40)",
                "create_mesh_effects(7040,1)",
                "new_mesh_groups(41)",
                "create_mesh_effects(7041,1)",
            ]
        );
        let map = &world.scene.map;
        assert_eq!(map.layers[0].mesh_groups, Some(MeshGroupsRef(7040)));
        assert_eq!(map.layers[1].mesh_groups, Some(MeshGroupsRef(7041)));
    }

    #[test]
    fn a_model_without_vertex_groups_has_no_mesh_groups_and_a_failed_make_neither_effects() {
        let mut world = lit_world();
        with(&mut world, 20, &[Section::VertexGroups]);
        world.scene.map.layers[0].mesh_groups = Some(MeshGroupsRef(3));
        set_up_map_layers(&mut world);
        let map = &world.scene.map;
        assert_eq!(map.layers[0].mesh_groups, None);
        assert_eq!(map.layers[1].mesh_groups, Some(MeshGroupsRef(7041)));
        assert_eq!(
            take(&mut world)
                .iter()
                .filter(|l| l.starts_with("create_mesh_effects"))
                .count(),
            1
        );
        let mut world = lit_world();
        with(&mut world, 10, &[Section::VertexGroups]);
        world.no_groups = true;
        set_up_map_layers(&mut world);
        assert_eq!(world.scene.map.layers[0].mesh_groups, None);
        assert!(
            !take(&mut world)
                .iter()
                .any(|l| l.starts_with("create_mesh_effects"))
        );
    }

    #[test]
    fn the_second_vertex_set_is_copied_where_the_row_asks_and_linked_to_the_mesh_groups() {
        let mut world = lit_world();
        world.scene.map.row.second_vertex_set = [1, 0];
        with(&mut world, 10, &[Section::VertexGroups]);
        with(&mut world, 20, &[Section::VertexGroups]);
        world.scene.map.layers[1].vertex_sets[1] = Some(VertexBufferRef(1));
        set_up_map_layers(&mut world);
        let map = &world.scene.map;
        assert_eq!(map.layers[0].vertex_sets[1], Some(VertexBufferRef(5011)));
        // the flag 0 clears the old set
        assert_eq!(map.layers[1].vertex_sets[1], None);
        let log = take(&mut world);
        assert!(log.contains(&"copy_vertex_list(11)".to_string()));
        assert!(!log.iter().any(|l| l.starts_with("copy_vertex_list(21")));
        let link: Vec<_> = log
            .iter()
            .filter(|l| l.starts_with("set_mesh_group_other"))
            .collect();
        assert_eq!(link, ["set_mesh_group_other_vertices(7040,Some(5011))"]);
        // the second layer asks, the first does not
        let mut world = lit_world();
        world.scene.map.row.second_vertex_set = [0, 7];
        with(&mut world, 20, &[Section::VertexGroups]);
        set_up_map_layers(&mut world);
        let log = take(&mut world);
        assert!(log.contains(&"copy_vertex_list(21)".to_string()));
        assert!(!log.iter().any(|l| l.starts_with("copy_vertex_list(11")));
        assert!(log.contains(&"set_mesh_group_other_vertices(7041,Some(5021))".to_string()));
    }

    #[test]
    fn a_copy_that_fails_or_a_layer_without_vertices_has_no_second_set() {
        let mut world = lit_world();
        world.scene.map.row.second_vertex_set = [1, 1];
        world.no_copy = true;
        world.scene.map.layers[0].vertex_sets[1] = Some(VertexBufferRef(3));
        set_up_map_layers(&mut world);
        assert_eq!(world.scene.map.layers[0].vertex_sets[1], None);
        let mut world = lit_world();
        world.scene.map.row.second_vertex_set = [1, 1];
        world.scene.map.layers[0].vertex_sets[0] = None;
        set_up_map_layers(&mut world);
        assert_eq!(world.scene.map.layers[0].vertex_sets[1], None);
        assert!(
            !take(&mut world)
                .iter()
                .any(|l| l.starts_with("copy_vertex_list(0"))
        );
    }

    #[test]
    fn mesh_groups_without_a_second_set_are_not_linked() {
        let mut world = lit_world();
        with(&mut world, 10, &[Section::VertexGroups]);
        set_up_map_layers(&mut world);
        assert!(
            !take(&mut world)
                .iter()
                .any(|l| l.starts_with("set_mesh_group_other"))
        );
    }

    /// The full set-up of map 5: models 40 and 41, vertices and sections.
    fn init_world() -> Rec {
        let mut world = fresh();
        world.map = 5;
        for model in [1040, 1041] {
            with(
                &mut world,
                model,
                &[Section::Collision, Section::AtOffset20],
            );
        }
        world
    }

    #[test]
    fn the_set_up_loads_both_layers_in_the_originals_order() {
        let mut world = init_world();
        world.zones_option = true;
        world.scene.map.part_selectors.set(7, 9);
        world.scene.map.tint = [1, 2, 3];
        world.scene.map.last_hit_model = Some(AssetRef(1));
        world.scene.map.layers[0].vertex_sets[1] = Some(VertexBufferRef(3));
        world.scene.map.layers[1].vertex_set = 1;
        init_map_model(&mut world);
        assert_eq!(
            take(&mut world),
            [
                "current_map",
                "current_map",
                "cached_asset(40)",
                "hold_last_asset(true)",
                "pin_last_asset(true)",
                "model_section(1040,28)",
                "model_vertices(1040)",
                "model_section(1040,32)",
                "map_has(0x80)",
                "new_zone_set(104032)",
                "cached_asset(41)",
                "hold_last_asset(true)",
                "pin_last_asset(true)",
                "model_section(1041,28)",
                "model_vertices(1041)",
                "model_section(1041,32)",
                "new_model_points",
                "texture_slot_of(40)",
                "texture_slot_of(41)",
                "init_map_sections",
                "vertex_bounds(1041)",
                "vertex_bounds(1042)",
            ]
        );
        let map = &world.scene.map;
        assert_eq!(map.row, row(5, 40, 41));
        assert_eq!(map.tint, [0xFF; 3]);
        // cleared, then part 1 set to 0: only the highest part is 1
        assert_eq!(map.part_selectors.highest, 1);
        assert!(map.part_selectors.values.iter().all(|v| *v == 0));
        assert_eq!(map.last_hit_model, None);
        assert_eq!(map.points, Some(ModelPointsHandle(77)));
        assert_eq!(map.zones, Some(ZoneSetRef(104033)));
        let (a, b) = (&map.layers[0], &map.layers[1]);
        assert_eq!(a.model, Some(AssetRef(1040)));
        assert_eq!(b.model, Some(AssetRef(1041)));
        assert_eq!(a.collision, Some(ModelSectionRef(104028)));
        assert_eq!(b.collision, Some(ModelSectionRef(104128)));
        assert_eq!(a.vertex_sets, [Some(VertexBufferRef(1041)), None]);
        assert_eq!(b.vertex_sets, [Some(VertexBufferRef(1042)), None]);
        assert_eq!(a.zone_section, Some(ModelSectionRef(104032)));
        assert_eq!(b.zone_section, Some(ModelSectionRef(104132)));
        assert_eq!((a.anim_texture_slot, b.anim_texture_slot), (41, 42));
        assert_eq!((a.vertex_set, b.vertex_set), (0, 0));
        assert_eq!((a.collision_enabled, b.collision_enabled), (1, 1));
        assert_eq!((a.visible, b.visible), (1, 1));
        // the bounds of both layers
        assert_eq!(map.opaque_bounds.1, IntVec3::new(1041, 2082, 3123));
        assert_eq!(map.bounds.1, IntVec3::new(1042, 2084, 3126));
    }

    #[test]
    fn the_set_up_applies_the_maps_pair_set_after_the_first_selector() {
        let mut world = init_world();
        world.map = 0x134;
        world.tables.rows.insert(0, row(0x134, 40, 41));
        init_map_model(&mut world);
        let selectors = world.scene.map.part_selectors;
        // set 2 (HfpMumbo): parts 17 and 18
        assert_eq!(selectors.values[0], 0);
        assert_eq!(selectors.highest, 18);
        assert_eq!(selectors.values[16], 200);
        assert_eq!(selectors.values[17], 201);
    }

    #[test]
    fn only_the_opaque_layer_gets_a_zone_set_and_only_with_the_option() {
        let mut world = init_world();
        init_map_model(&mut world);
        assert_eq!(world.scene.map.zones, None);
        assert!(take(&mut world).contains(&"map_has(0x80)".to_string()));
        // a zone section is needed: the option is not even asked without one
        let mut world = init_world();
        world.zones_option = true;
        world
            .present
            .remove(&(1040, section_number(Section::AtOffset20)));
        init_map_model(&mut world);
        assert_eq!(world.scene.map.zones, None);
        assert!(!take(&mut world).iter().any(|l| l.starts_with("map_has")));
        // the translucent layer's zone section makes no zone set
        let mut world = init_world();
        world.zones_option = true;
        world
            .present
            .remove(&(1040, section_number(Section::AtOffset20)));
        world.tables.rows[0].opaque_model = 0;
        init_map_model(&mut world);
        assert_eq!(world.scene.map.zones, None);
        assert_eq!(
            world.scene.map.layers[1].zone_section,
            Some(ModelSectionRef(104132))
        );
        // a zone set that is not made
        let mut world = init_world();
        world.zones_option = true;
        world.no_zones = true;
        init_map_model(&mut world);
        assert_eq!(world.scene.map.zones, None);
    }

    #[test]
    fn a_row_without_models_clears_the_layers_it_has_none_for() {
        let mut world = init_world();
        world.tables.rows[0].translucent_model = 0;
        let map = &mut world.scene.map;
        map.layers[1].model = Some(AssetRef(1));
        map.layers[1].collision = Some(ModelSectionRef(2));
        map.layers[1].vertex_sets[0] = Some(VertexBufferRef(3));
        map.layers[1].zone_section = Some(ModelSectionRef(4));
        map.layers[1].anim_texture_slot = 9;
        map.layers[1].collision_enabled = 1;
        map.layers[1].mesh_groups = Some(MeshGroupsRef(5));
        map.layers[1].textures = Some(TextureBlockRef(6));
        init_map_model(&mut world);
        let b = &world.scene.map.layers[1];
        assert_eq!(b.model, None);
        assert_eq!(b.collision, None);
        assert_eq!(b.vertex_sets[0], None);
        assert_eq!(b.zone_section, None);
        assert_eq!(b.anim_texture_slot, 0);
        assert_eq!(b.collision_enabled, 0);
        // what the original does not touch stays
        assert_eq!(b.mesh_groups, Some(MeshGroupsRef(5)));
        assert_eq!(b.textures, Some(TextureBlockRef(6)));
        assert_eq!(b.visible, 1);
        let log = take(&mut world);
        assert!(!log.contains(&"texture_slot_of(0)".to_string()));
        assert!(log.contains(&"texture_slot_of(40)".to_string()));
        // no opaque model either
        let mut world = init_world();
        world.tables.rows[0].opaque_model = 0;
        init_map_model(&mut world);
        assert_eq!(world.scene.map.layers[0].model, None);
        assert_eq!(world.scene.map.layers[0].collision_enabled, 0);
        assert_eq!(world.scene.map.zones, None);
    }

    #[test]
    fn a_layer_without_a_collision_section_is_not_collidable() {
        let mut world = init_world();
        world
            .present
            .remove(&(1041, section_number(Section::Collision)));
        init_map_model(&mut world);
        let map = &world.scene.map;
        assert_eq!(map.layers[0].collision_enabled, 1);
        assert_eq!(map.layers[1].collision_enabled, 0);
        assert_eq!(map.layers[1].collision, None);
    }

    #[test]
    #[should_panic(expected = "map model: map 9 has no row")]
    fn the_set_up_of_a_map_without_a_row_panics() {
        let mut world = init_world();
        world.map = 9;
        init_map_model(&mut world);
    }

    #[test]
    #[should_panic(expected = "map model: asset 40 of map 5 is not available")]
    fn the_set_up_without_the_asset_panics() {
        let mut world = init_world();
        world.no_asset = true;
        init_map_model(&mut world);
    }

    #[test]
    fn free_layer_frees_what_the_layer_holds_and_leaves_two_handles() {
        let mut world = lit_world();
        let a = &mut world.scene.map.layers[0];
        a.textures = Some(TextureBlockRef(1));
        a.vertex_sets[1] = Some(VertexBufferRef(2));
        a.mesh_groups = Some(MeshGroupsRef(3));
        a.point_lights = Some(PointLightGridRef(4));
        a.vertex_effects = Some(Box::default());
        a.vertex_effect_section = Some(ModelSectionRef(5));
        free_layer(&mut world, MapLayer::Opaque);
        assert_eq!(
            take(&mut world),
            [
                "free_textures(1)",
                "free_vertex_list(2)",
                "free_mesh_groups(3)",
                "free_point_lights(4)",
                "free_vertex_effects(Some(5))",
            ]
        );
        let a = &world.scene.map.layers[0];
        assert_eq!(a.textures, None);
        assert_eq!(a.point_lights, None);
        assert!(a.vertex_effects.is_none());
        assert_eq!(a.vertex_sets[1], Some(VertexBufferRef(2)));
        assert_eq!(a.mesh_groups, Some(MeshGroupsRef(3)));
        assert_eq!(a.vertex_effect_section, Some(ModelSectionRef(5)));
        // the other layer is untouched, an empty layer frees nothing
        free_layer(&mut world, MapLayer::Translucent);
        assert!(take(&mut world).is_empty());
    }

    #[test]
    fn the_free_of_the_map_model_releases_models_zones_points_and_sections() {
        let mut world = lit_world();
        world.scene.map.zones = Some(ZoneSetRef(8));
        world.scene.map.points = Some(ModelPointsHandle(9));
        world.scene.map.sections.records = vec![Default::default(); 2];
        world.scene.map.layers[1].textures = Some(TextureBlockRef(1));
        free_map_model_data(&mut world);
        assert_eq!(
            take(&mut world),
            [
                "free_textures(1)",
                "hold_asset(40,false)",
                "pin_asset(40,false)",
                "free_asset(40)",
                "hold_asset(41,false)",
                "pin_asset(41,false)",
                "free_asset(41)",
                "free_zone_set(8)",
                "free_model_points(Some(9))",
                "free_map_sections",
            ]
        );
        let map = &world.scene.map;
        assert_eq!((map.layers[0].model, map.layers[1].model), (None, None));
        // the zone set and the point buffer stay
        assert_eq!(map.zones, Some(ZoneSetRef(8)));
        assert_eq!(map.points, Some(ModelPointsHandle(9)));
        assert_eq!(map.layers[1].textures, None);
    }

    #[test]
    fn the_free_skips_what_is_not_there_and_hands_the_points_on_as_they_are() {
        let mut world = lit_world();
        world.scene.map.layers[0].model = None;
        free_map_model_data(&mut world);
        assert_eq!(
            take(&mut world),
            [
                "hold_asset(41,false)",
                "pin_asset(41,false)",
                "free_asset(41)",
                "free_model_points(None)",
            ]
        );
        let mut world = lit_world();
        world.scene.map.layers[1].model = None;
        free_map_model_data(&mut world);
        assert_eq!(world.log[0], "hold_asset(40,false)");
        assert_eq!(world.log.len(), 4);
    }

    #[test]
    fn the_textures_of_a_map_come_from_its_rows_models() {
        let mut world = fresh();
        load_map_textures(&mut world, MapId(5));
        assert_eq!(
            take(&mut world),
            [
                "mark_map_asset",
                "cached_asset(40)",
                "load_model_textures(1040)",
                "mark_map_asset",
                "cached_asset(41)",
                "load_model_textures(1041)",
            ]
        );
        let map = &world.scene.map;
        assert_eq!(map.layers[0].textures, Some(TextureBlockRef(10040)));
        assert_eq!(map.layers[1].textures, Some(TextureBlockRef(10041)));
        // map 6 has no translucent model: its layer is left alone
        world.scene.map.layers[1].textures = Some(TextureBlockRef(1));
        load_map_textures(&mut world, MapId(6));
        assert_eq!(
            world.scene.map.layers[0].textures,
            Some(TextureBlockRef(10042))
        );
        assert_eq!(world.scene.map.layers[1].textures, Some(TextureBlockRef(1)));
        // a block that is not made
        world.no_textures = true;
        load_map_textures(&mut world, MapId(5));
        assert_eq!(world.scene.map.layers[0].textures, None);
    }

    #[test]
    #[should_panic(expected = "map model: map 8 has no row")]
    fn the_textures_of_a_map_without_a_row_panic() {
        let mut world = fresh();
        load_map_textures(&mut world, MapId(8));
    }
}
