//! The sky: two layers of models drawn behind the map (`D_80128770`,
//! `core2/1E9F060.c` part; the leaf `sky` is 4d's module `world::scene::sky`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g1/scene_draw.md` T3 and T4,
//! which [`Scene::sky`](super::Scene::sky) holds. The functions (F14 to F20 and
//! the helper H5) are ported by the rest of that plan.

use crate::actors::framework::world::{AssetRef, MeshGroupsRef, TextureBlockRef, VertexBufferRef};
use crate::world::scene::map_layers::PartSelectors;
use bt_render::model::settings::ModelPointsHandle;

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
