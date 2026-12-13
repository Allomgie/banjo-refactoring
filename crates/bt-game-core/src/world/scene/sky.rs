//! `world::scene::sky` (TU `gc/skyDll.c`, overlay `gcskyDll`): the sky of a
//! map. A table (ROM content) gives each map with a sky up to two sky layers:
//! a model, a scale, a turn rate and whether the layer gets a second vertex
//! set. Loading the sky takes the current map's row and, per layer with a
//! model, loads the model and (unless the layer has them) its textures, holds
//! and pins it, creates its mesh groups with their mesh effects, a point
//! buffer and the second vertex set where the row asks; it sets all of the
//! sky's part selectors and works out the far distance from the layers'
//! vertex bounds. The free undoes it by the current map's row; a third step
//! loads the layers' textures of a given map; the lens flare asks whether the
//! map has a sky.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_gcskyDll` | [`SkyTable::row`] |
//! | `gcskyDll_entrypoint_0` | [`free_sky_layers`] |
//! | `gcskyDll_entrypoint_1` | [`load_sky_layers`] (helper `load_sky_layer`) |
//! | `gcskyDll_entrypoint_2` | [`load_sky_layer_textures`] |
//! | `gcskyDll_entrypoint_3` | [`map_has_sky`] |
//!
//! Original globals: the table `D_80800510_gcskyDll` (ROM content of the
//! overlay: rows of 0x24 bytes up to the row of map 0, which is the
//! terminator) is [`SkyTable`], the field [`Scene::sky_table`](super::Scene::sky_table);
//! the block the functions work on is `D_80128770`, the root's
//! [`Scene::sky`](super::Scene::sky) ([`Sky`](super::sky_layers::Sky)). The
//! original takes the block's address as an argument; the port reads it
//! through [`SceneState`].
//!
//! Equivalence decisions:
//!
//! * The functions take the world through one narrow trait, [`SkyServices`],
//!   which names every call of the leaf to another module (the plan's
//!   `SkyWorld` alias of the wide traits would make every implementor carry
//!   about ninety methods; the real world forwards each method to the module
//!   that owns the callee; the leaf `map_model` does the same).
//! * The table keeps its terminator row, so the original's answer for an
//!   unknown map (the terminator, never NULL) is the port's: [`SkyTable::row`]
//!   returns the terminator row, and the free and the load of a map without a
//!   row read that row's layers.
//! * The vertex bounds are taken as the original takes them: each of the six
//!   words through a float (`mlAbsF`), back to an integer, and compared as a
//!   float against the extent. The plan's integer shortcut (`i32::abs`) is
//!   exact for model halfwords; this form needs no such assumption and
//!   traps, as the console does, for a bound the float cannot hold.
//! * The far distance is the extent's length truncated to an integer, plus
//!   100, converted back (`+ 100` wraps as the integer add does). `time` is
//!   stored before it (the assembly's order; the C source lists them the
//!   other way round).
//! * G-L7-14 (reproduced): [`map_has_sky`] compares the row's address with
//!   NULL, and the row is never NULL: every map "has a sky".
//! * G-L7-15 (reproduced): [`free_sky_layers`] releases the models by the
//!   **current map's** row, not by what [`load_sky_layers`] loaded; when the
//!   current map changed between the two, the original releases other ids and
//!   leaves the loaded ones held.
//! * Q-4dL7-39 (reproduced): [`load_sky_layer_textures`] overwrites the
//!   layers' texture handles without freeing them (the root frees them
//!   before, in 4b-1's order, or the original leaks). The port's handle is
//!   `Copy`, so nothing is lost but the original's leak; nothing is
//!   observable.
//! * A row's model id is a signed halfword that the original hands on
//!   sign-extended; the services take it as an `i16` (the real world's
//!   forwarding to the asset cache narrows it as the cache indexes it).
//! * [`SkyServices::cached_asset`] answers `None` where the original would
//!   dereference NULL (the cache stops the game for an id it cannot load):
//!   the port panics with the id.

use super::SceneState;
use super::map_layers::PartSelectors;
use super::sky_layers::set_sky_part;
use crate::actors::framework::world::{
    AssetRef, MeshGroupsRef, ModelSectionRef, TextureBlockRef, VertexBufferRef,
};
use crate::world::manager::MapId;
use crate::world::mesh_fx::MeshEffectHost;
use bt_assets::model::Section;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{IntVec3, Vec3, length};
use bt_render::model::settings::ModelPointsHandle;

/// T1 \[fixed\]. One sky layer of a table row (`SkyDef`, the layer's four
/// words at +4 of the row's 0x10-byte steps).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkyLayerRow {
    /// +0x04 + 0x10 n: the layer's model asset id, 0 for none.
    pub model: i16,
    /// +0x08 + 0x10 n: the layer's scale ([`SkyLayer::scale`](super::sky_layers::SkyLayer::scale)).
    pub scale: f32,
    /// +0x0C + 0x10 n: the layer's turn rate.
    pub turn_rate: f32,
    /// +0x10 + 0x10 n: a word tested against 0 (O1): whether the layer gets
    /// a second vertex set. The word of the second layer is the row's last.
    pub second_vertex_set: i32,
}

/// T2 \[fixed\]. A row of the table (0x24 bytes): the map and its two
/// layers. The map stays an `i16` (the terminator is map 0, not a
/// [`MapId`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkyRow {
    /// +0x00.
    pub map: i16,
    pub layers: [SkyLayerRow; 2],
}

/// T3 \[fixed\]. The sky table (`D_80800510_gcskyDll`), terminator row last.
/// The default is the terminator row alone: a map has no sky.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyTable {
    pub rows: Vec<SkyRow>,
}

impl Default for SkyTable {
    fn default() -> Self {
        SkyTable {
            rows: vec![SkyRow::default()],
        }
    }
}

/// The size of a row in the overlay's table.
const ROW_SIZE: usize = 0x24;

/// The code literal added to the extent's length (`gcskyDll_entrypoint_1`).
pub const FAR_MARGIN: i32 = 100;

/// The code literal the mesh effects of a layer's mesh groups are made for.
const SKY_HOST: MeshEffectHost = MeshEffectHost(3);

impl SkyTable {
    /// Reads the overlay's table from its bytes (big-endian), up to and with
    /// the terminator row.
    ///
    /// # Panics
    ///
    /// "sky table: no terminator row": the bytes end before a row of map 0
    /// (the original scans on beyond the table).
    pub fn from_bytes(bytes: &[u8]) -> SkyTable {
        let half = |at: usize| i16::from_be_bytes([bytes[at], bytes[at + 1]]);
        let word = |at: usize| [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]];
        let layer = |row: usize, n: usize| {
            let at = row + 0x10 * n;
            SkyLayerRow {
                model: half(at + 4),
                scale: f32::from_be_bytes(word(at + 8)),
                turn_rate: f32::from_be_bytes(word(at + 0xC)),
                second_vertex_set: i32::from_be_bytes(word(at + 0x10)),
            }
        };
        let mut rows = Vec::new();
        for row in (0..).map(|n| n * ROW_SIZE) {
            assert!(
                row + ROW_SIZE <= bytes.len(),
                "sky table: no terminator row"
            );
            let map = half(row);
            rows.push(SkyRow {
                map,
                layers: [layer(row, 0), layer(row, 1)],
            });
            if map == 0 {
                return SkyTable { rows };
            }
        }
        unreachable!("the loop ends by a return or the assertion")
    }

    /// F1 \[fixed\]. The row of a map, or the terminator row where the table
    /// has none (never NULL).
    ///
    /// # Panics
    ///
    /// "sky table: no terminator row": the table has no row of map 0 (the
    /// original scans on beyond the table).
    #[doc(alias = "func_80800000_gcskyDll")]
    pub fn row(&self, map: MapId) -> &SkyRow {
        for row in &self.rows {
            if row.map == 0 || i32::from(row.map) == i32::from(map.0) {
                return row;
            }
        }
        panic!("sky table: no terminator row");
    }
}

/// What the leaf calls in other modules (one narrow trait, standing note
/// (12)). Each method names its original; the real world forwards it to the
/// module that owns it. The methods that `map_model`'s trait has too (the
/// asset cache, the vertex lists, the mesh groups, the textures) are the
/// same services.
pub trait SkyServices {
    /// The current map (`func_800EA05C`).
    fn current_map(&mut self) -> MapId;

    /// The asset of an id, loaded on a miss (`func_800D674C`); `None` where
    /// the cache cannot give it.
    fn cached_asset(&mut self, id: i16) -> Option<AssetRef>;
    /// Adds or removes a hold on the asset just fetched (`func_800D70D0`).
    fn hold_last_asset(&mut self, hold: bool);
    /// Pins or unpins the asset just fetched (`func_800D71F4`).
    fn pin_last_asset(&mut self, pin: bool);
    /// Adds or removes a hold on the asset of an id (`func_800D70F8`).
    fn hold_asset(&mut self, id: i16, hold: bool);
    /// Pins or unpins the asset of an id (`func_800D721C`).
    fn pin_asset(&mut self, id: i16, pin: bool);
    /// Frees the cache's entry of an id (`func_800D6CEC`).
    fn free_asset(&mut self, id: i16);
    /// Marks the next asset as the map's (`func_800D5B24`).
    fn mark_map_asset(&mut self);
    /// A section of a model (`func_800B274C` for the mesh groups' section).
    fn model_section(&mut self, model: AssetRef, section: Section) -> Option<ModelSectionRef>;
    /// The vertex list of a model (`func_800B2840`).
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef;
    /// The bounds of a vertex list (`func_800B2198`): the low and the high
    /// corner.
    fn vertex_bounds(&mut self, vertices: VertexBufferRef) -> (IntVec3, IntVec3);
    /// A copy of a vertex list (`func_800B2400`, with the flag 1).
    fn copy_vertex_list(&mut self, vertices: VertexBufferRef) -> Option<VertexBufferRef>;
    /// Frees a vertex list (`func_800B23E0`).
    fn free_vertex_list(&mut self, vertices: VertexBufferRef);

    /// The mesh groups of a model asset (`_glidmake_entrypoint_5`); the
    /// allocator never answers NULL.
    fn new_mesh_groups(&mut self, model_asset: i16) -> MeshGroupsRef;
    /// Frees mesh groups (`_glidmake_entrypoint_4`).
    fn free_mesh_groups(&mut self, groups: MeshGroupsRef);
    /// Makes the mesh effects of mesh groups for a host
    /// (`_idworldmake_entrypoint_0`).
    fn create_mesh_effects(&mut self, owner: MeshGroupsRef, host: MeshEffectHost);

    /// The textures of a model (`_dbtex_entrypoint_0` over `func_800B27FC`).
    fn load_model_textures(&mut self, model: AssetRef) -> Option<TextureBlockRef>;
    /// Frees a texture block (`_dbtex_entrypoint_1`).
    fn free_textures(&mut self, textures: TextureBlockRef);

    /// A new point buffer (`func_800DBFF8`).
    fn new_model_points(&mut self) -> ModelPointsHandle;
    /// Frees a point buffer (`func_800DBFD8`).
    fn remove_model_points(&mut self, points: ModelPointsHandle);
}

/// The world the leaf's functions need.
pub trait SkyWorld: SceneState + SkyServices {}

impl<W: SceneState + SkyServices> SkyWorld for W {}

/// The asset of a layer's model, which must exist.
///
/// # Panics
///
/// "sky: asset {id} is not available": the original would dereference NULL.
fn asset_of<W: SkyServices>(world: &mut W, id: i16) -> AssetRef {
    world
        .cached_asset(id)
        .unwrap_or_else(|| panic!("sky: asset {id} is not available"))
}

/// F2 \[fixed\]. Frees the sky's layers: per layer the points, the mesh
/// groups, the textures and the second vertex set are freed and cleared, the
/// first vertex set is cleared, and a model is held and pinned no more and its
/// cache entry freed, by the id of the **current map's** row (G-L7-15).
#[doc(alias = "gcskyDll_entrypoint_0")]
pub fn free_sky_layers<W: SkyWorld>(world: &mut W) {
    let map = world.current_map();
    let row = *world.scene().sky_table.row(map);
    for (n, layer_row) in row.layers.iter().enumerate() {
        if let Some(points) = world.scene_mut().sky.layers[n].points.take() {
            world.remove_model_points(points);
        }
        if let Some(groups) = world.scene_mut().sky.layers[n].mesh_groups.take() {
            world.free_mesh_groups(groups);
        }
        if let Some(textures) = world.scene_mut().sky.layers[n].textures.take() {
            world.free_textures(textures);
        }
        if let Some(vertices) = world.scene_mut().sky.layers[n].vertex_sets[1].take() {
            world.free_vertex_list(vertices);
        }
        world.scene_mut().sky.layers[n].vertex_sets[0] = None;
        if world.scene().sky.layers[n].model.is_some() {
            let id = layer_row.model;
            world.hold_asset(id, false);
            world.pin_asset(id, false);
            world.free_asset(id);
            world.scene_mut().sky.layers[n].model = None;
        }
    }
}

/// F3 \[fixed\]. Loads the sky of the current map: per layer with a model,
/// its model, textures, mesh groups, points and vertex sets; then all the
/// part selectors and the far distance.
///
/// # Panics
///
/// "sky: asset {id} is not available" (see [`SkyServices::cached_asset`]);
/// the float-to-int traps of the console for a bound or an extent the float
/// cannot hold.
#[doc(alias = "gcskyDll_entrypoint_1")]
pub fn load_sky_layers<W: SkyWorld>(world: &mut W) {
    let map = world.current_map();
    let row = *world.scene().sky_table.row(map);
    let mut extent = Vec3::new(0.0, 0.0, 0.0);
    for (n, layer_row) in row.layers.iter().enumerate() {
        load_sky_layer(world, n, layer_row, &mut extent);
    }
    world.scene_mut().sky.part_selectors = PartSelectors {
        highest: 1,
        values: [1; PartSelectors::CAPACITY],
    };
    set_sky_part(world, 1, 1);
    let far = truncate_to_i32(length(&extent)).wrapping_add(FAR_MARGIN);
    let sky = &mut world.scene_mut().sky;
    sky.time = 0.0;
    sky.far = far as f32;
}

/// One layer's loads (the helper of F3): the layer's fields are cleared, and
/// a layer with a model then loads, and grows the extent by its bounds.
fn load_sky_layer<W: SkyWorld>(world: &mut W, n: usize, row: &SkyLayerRow, extent: &mut Vec3) {
    {
        let layer = &mut world.scene_mut().sky.layers[n];
        layer.mesh_groups = None;
        layer.model = None;
        layer.points = None;
        layer.vertex_sets = [None, None];
        layer.vertex_set = 0;
    }
    if row.model == 0 {
        return;
    }
    let id = row.model;
    let model = asset_of(world, id);
    world.scene_mut().sky.layers[n].model = Some(model);
    if world.scene().sky.layers[n].textures.is_none() {
        world.scene_mut().sky.layers[n].textures = world.load_model_textures(model);
    }
    world.hold_last_asset(true);
    world.pin_last_asset(true);
    if world.model_section(model, Section::VertexGroups).is_some() {
        let groups = world.new_mesh_groups(id);
        world.scene_mut().sky.layers[n].mesh_groups = Some(groups);
        world.create_mesh_effects(groups, SKY_HOST);
    }
    let points = world.new_model_points();
    world.scene_mut().sky.layers[n].points = Some(points);
    let vertices = world.model_vertices(model);
    world.scene_mut().sky.layers[n].vertex_sets[0] = Some(vertices);
    let (low, high) = world.vertex_bounds(vertices);
    grow_extent(extent, low);
    grow_extent(extent, high);
    let layer = &mut world.scene_mut().sky.layers[n];
    layer.scale = row.scale;
    layer.turn_rate = row.turn_rate;
    if row.second_vertex_set != 0 {
        world.mark_map_asset();
        let copy = world.copy_vertex_list(vertices);
        world.scene_mut().sky.layers[n].vertex_sets[1] = copy;
    }
}

/// Raises each of the extent's axes to a corner's absolute value (through a
/// float and back, as the original takes it).
fn grow_extent(extent: &mut Vec3, corner: IntVec3) {
    let absolute = |value: i32| truncate_to_i32(abs_f32(value as f32)) as f32;
    let corner = [absolute(corner.x), absolute(corner.y), absolute(corner.z)];
    for (axis, bound) in [&mut extent.x, &mut extent.y, &mut extent.z]
        .into_iter()
        .zip(corner)
    {
        if *axis < bound {
            *axis = bound;
        }
    }
}

/// F4 \[fixed\]. Loads the layers' textures of a map (Q-4dL7-39: the old
/// handle is overwritten).
///
/// # Panics
///
/// "sky: asset {id} is not available" (see [`SkyServices::cached_asset`]).
#[doc(alias = "gcskyDll_entrypoint_2")]
pub fn load_sky_layer_textures<W: SkyWorld>(world: &mut W, map: MapId) {
    let row = *world.scene().sky_table.row(map);
    for (n, layer_row) in row.layers.iter().enumerate() {
        if layer_row.model != 0 {
            world.mark_map_asset();
            let model = asset_of(world, layer_row.model);
            let textures = world.load_model_textures(model);
            world.scene_mut().sky.layers[n].textures = textures;
        }
    }
}

/// F5 \[fixed\]. Whether the current map has a sky: always (G-L7-14).
#[doc(alias = "gcskyDll_entrypoint_3")]
pub fn map_has_sky<W: SceneState + SkyServices>(world: &mut W) -> bool {
    let map = world.current_map();
    let _ = world.scene().sky_table.row(map);
    true
}

#[cfg(test)]
mod tests;
