//! The sky: two layers of models drawn behind the map (`D_80128770`,
//! `core2/1E995C0.c`; the leaf `sky` is 4d's module `world::scene::sky`).
//!
//! The records of `g1/scene_draw.md` T3 and T4 (declared by wave 4b's step
//! K0-D), which [`Scene::sky`](super::Scene::sky) holds, and the functions of
//! the plan's rest (step `rest_scene_draw`):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BFCD0` | [`set_sky_part`] |
//! | `func_800BFD00` | [`apply_sky_part_selectors`] |
//! | `func_800BFD6C` | [`draw_sky`] (F14, with [`flip_vertex_sets`], H5) |
//! | `func_800BFF28` | [`free_sky`] (F15) |
//! | `func_800BFF4C` | [`load_sky`] (F16) |
//! | `func_800BFF70` | [`advance_sky`] (F17) |
//! | `func_800BFFA0` | [`Sky::layer_mesh_groups`] (F18) |
//! | `func_800BFFB4` | [`sky_point`] (F19) |
//! | `func_800C0064` | [`load_sky_textures`] (F20) |
//!
//! Dropped (D-20, defragmentation): `func_800BFFF4`.
//!
//! Original global: `D_80128770` (0x140 bytes) is [`Scene::sky`](super::Scene::sky);
//! the original keeps each field of a layer as an array of two inside the
//! block, the port one [`SkyLayer`] per layer.
//!
//! Equivalence decisions:
//!
//! * `func_800BFCD0` and `func_800BFD00` are the sky's twins of the map's
//!   `func_800BF744` and `func_800BF774` (the plan merges them into
//!   `scene_map.md`'s F29 and F30). `func_800BFD00` is `map_layers`'
//!   [`apply_part_selectors`] over the sky's selectors; `func_800BFCD0` is
//!   written here over the sky's [`PartSelectors`] fields, since the map's
//!   `PartSelectors::set` (F29) is not on main.
//! * The original's second parameter of `func_800BFD6C` is unused; its
//!   first, the display list, goes to the perspective.
//! * A layer's drawn vertex set is an index word that the original uses
//!   unchecked; the port panics for a word that is not 0 or 1 (the set-up
//!   stores 0 and the flip is `^ 1`, plan T3).
//! * The leaf's entry points (`_gcskyDll_entrypoint_0` to `_2`) take the
//!   block's address; the leaf reads the block through
//!   [`SceneState`], so the up-calls take none.

use super::map_layers::{PartSelectors, apply_part_selectors};
use super::{SceneState, SceneWorld};
use crate::actors::framework::world::{
    AssetRef, EngineWorld, MeshGroupsRef, ModelRenderWorld, TextureBlockRef, VertexBufferRef,
};
use crate::subsystems::camera::ViewWorld;
use crate::world::manager::{ManagerWorld, MapId};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::{GeometryTable, ModelPointsHandle};

/// T3 \[fixed\]. One of the two sky layers (the original keeps each field as an array of two).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkyLayer {
    /// +0x00.
    pub points: Option<ModelPointsHandle>,
    /// +0x08.
    pub mesh_groups: Option<MeshGroupsRef>,
    /// +0x10.
    pub model: Option<AssetRef>,
    /// +0x18.
    pub textures: Option<TextureBlockRef>,
    /// +0x20.
    pub vertex_sets: [Option<VertexBufferRef>; 2],
    /// +0x120: degrees of yaw per unit of the sky's time.
    pub turn_rate: f32,
    /// +0x128.
    pub scale: f32,
    /// +0x138: which vertex set is drawn, 0 or 1 (a word).
    pub vertex_set: i32,
}

/// T4 \[fixed\]. The sky (`D_80128770`, 0x140 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sky {
    pub layers: [SkyLayer; 2],
    /// +0x30.
    pub part_selectors: PartSelectors,
    /// +0x130: the far clip distance of the sky's draw.
    pub far: f32,
    /// +0x134.
    pub time: f32,
}

impl Sky {
    /// F18 \[fixed\]. A layer's mesh groups. No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If the layer is not 0 or 1 (the original reads the words behind the
    /// mesh groups).
    #[doc(alias = "func_800BFFA0")]
    pub fn layer_mesh_groups(&self, layer: usize) -> Option<MeshGroupsRef> {
        self.layers[layer].mesh_groups
    }
}

/// The near clip distance of the sky's draw.
const SKY_NEAR: f32 = 5.0;

/// `func_800BFCD0`. Stores a part's value in the sky's selectors and raises
/// the highest part set so far to the part.
///
/// # Panics
///
/// If the part is outside 1 to 59: the original stores part 0 into the
/// highest part (a part of 0 or less corrupts the count) and parts above 59
/// behind the block's selectors (Q-4b1-6, a narrowed domain; the game's
/// callers set parts 1 and up).
#[doc(alias = "func_800BFCD0")]
pub fn set_sky_part<W: SceneState>(world: &mut W, part: i32, value: i32) {
    assert!(
        (1..=PartSelectors::CAPACITY as i32).contains(&part),
        "sky part selectors: the part is one of the 59 the block has room for"
    );
    let selectors = &mut world.scene_mut().sky.part_selectors;
    selectors.values[(part - 1) as usize] = value;
    if part > selectors.highest {
        selectors.highest = part;
    }
}

/// `func_800BFD00`. Gives the draw settings every part's value of the sky's
/// selectors, from part 1 to the highest (ascending); the map's
/// [`apply_part_selectors`] over the sky's.
///
/// # Panics
///
/// As [`apply_part_selectors`].
#[doc(alias = "func_800BFD00")]
pub fn apply_sky_part_selectors<W: SceneState + ModelRenderWorld>(world: &mut W) {
    let selectors = world.scene().sky.part_selectors;
    apply_part_selectors(world, &selectors);
}

/// The vertex set a layer's index word names.
///
/// # Panics
///
/// If the word is not 0 or 1: the original indexes the layer's words by it
/// without a test.
fn shown_set(vertex_set: i32) -> usize {
    match vertex_set {
        0 => 0,
        1 => 1,
        _ => panic!("sky layer: the vertex set index is beyond the layer's two vertex sets"),
    }
}

/// F14 \[fixed\]. Draws the sky around the camera, if the first layer has a
/// model: the clip range widened to the sky's and restored at the end (also
/// when the second layer has no model), the perspective loaded once, then
/// each layer with a model at the camera's position, turned about the
/// vertical axis by its turn rate times the sky's time.
///
/// # Panics
///
/// If a layer's drawn vertex set is not 0 or 1 (see `shown_set`).
#[doc(alias = "func_800BFD6C")]
pub fn draw_sky<W: SceneState + ViewWorld + ModelRenderWorld + ManagerWorld>(
    world: &mut W,
    list: &mut DisplayList,
) {
    if world.scene().sky.layers[0].model.is_none() {
        return;
    }
    let (near, far) = world.clip_range();
    let sky_far = world.scene().sky.far;
    world.set_clip_range(SKY_NEAR, sky_far);
    let camera = world.camera_position();
    world.load_perspective(list);
    for index in 0..2 {
        let layer = world.scene().sky.layers[index];
        let Some(model) = layer.model else {
            continue;
        };
        let rotation = Vec3 {
            x: 0.0,
            y: layer.turn_rate * world.scene().sky.time,
            z: 0.0,
        };
        apply_sky_part_selectors(world);
        world.set_point_buffer(layer.points);
        world.set_texture_block(layer.textures);
        let shown = shown_set(layer.vertex_set);
        world.set_vertex_block(layer.vertex_sets[shown]);
        world.select_geometry_table(GeometryTable::ScaledAndMoved);
        world.draw_model(
            list,
            Some(&camera),
            Some(&rotation),
            layer.scale,
            None,
            Some(model),
        );
        let next = flip_vertex_sets(world, layer.mesh_groups, layer.vertex_sets, shown);
        world.scene_mut().sky.layers[index].vertex_set = next as i32;
    }
    world.set_clip_range(near, far);
}

/// H5 \[preferred; the block the map layer and the sky layer share\]. With a
/// second vertex set and the world's update enabled: the mesh groups (if
/// any) get the shown set as their other list, the other set becomes the
/// shown one, and the mesh groups get it as their list. Returns the index
/// shown from now on (unchanged without a second set or with the update
/// off; the update's switch is asked only for a layer with a second set).
pub fn flip_vertex_sets<W: ModelRenderWorld + ManagerWorld>(
    world: &mut W,
    groups: Option<MeshGroupsRef>,
    sets: [Option<VertexBufferRef>; 2],
    shown: usize,
) -> usize {
    if sets[1].is_none() || world.update_enabled() == 0 {
        return shown;
    }
    if let Some(groups) = groups {
        world.set_mesh_group_other_vertices(groups, sets[shown]);
    }
    let next = shown ^ 1;
    if let Some(groups) = groups {
        world.set_mesh_group_vertices(groups, sets[next]);
    }
    next
}

/// F15 \[fixed\]. Frees the sky (the leaf's step).
#[doc(alias = "func_800BFF28")]
pub fn free_sky<W: SceneWorld>(world: &mut W) {
    world.free_sky_layers();
}

/// F16 \[fixed\]. Loads the sky of the current map (the leaf's step).
#[doc(alias = "func_800BFF4C")]
pub fn load_sky<W: SceneWorld>(world: &mut W) {
    world.load_sky_layers();
}

/// F17 \[fixed\]. Adds the frame's time to the sky's time.
#[doc(alias = "func_800BFF70")]
pub fn advance_sky<W: SceneState + EngineWorld>(world: &mut W) {
    let delta = world.frame_time().delta();
    world.scene_mut().sky.time += delta;
}

/// F19 \[fixed; O6: returned\]. Point `index` of a layer's point buffer;
/// `None` for a layer without one.
///
/// # Panics
///
/// If the layer is not 0 or 1, or the index is not a place of the point
/// buffer (`ModelPoints::get`).
#[doc(alias = "func_800BFFB4")]
pub fn sky_point<W: SceneState + EngineWorld>(
    world: &mut W,
    layer: usize,
    index: i32,
) -> Option<Vec3> {
    let points = world.scene().sky.layers[layer].points?;
    Some(world.model_points(points).get(index))
}

/// F20 \[fixed\]. Loads the layers' textures for a map (the leaf's step).
#[doc(alias = "func_800C0064")]
pub fn load_sky_textures<W: SceneWorld>(world: &mut W, map: MapId) {
    world.load_sky_layer_textures(map);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layers_vertex_set_is_zero_or_one() {
        assert_eq!(shown_set(0), 0);
        assert_eq!(shown_set(1), 1);
    }

    #[test]
    #[should_panic(
        expected = "sky layer: the vertex set index is beyond the layer's two vertex sets"
    )]
    fn a_third_vertex_set_panics() {
        let _ = shown_set(2);
    }

    #[test]
    fn the_mesh_groups_of_a_layer() {
        let mut sky = Sky::default();
        sky.layers[1].mesh_groups = Some(MeshGroupsRef(7));
        assert_eq!(sky.layer_mesh_groups(0), None);
        assert_eq!(sky.layer_mesh_groups(1), Some(MeshGroupsRef(7)));
    }
}
