//! The map's two models and the block that holds them (`D_801285B0`,
//! `core2/1E97EF0.c`): the layer records, the map's row, the part selectors and
//! the sections' check.
//!
//! Skeleton of wave 4b's step K0-D: the records of `g1/scene_map.md` T5 to T9,
//! which [`Scene::map`](super::Scene::map) holds. The functions (F3 to F37:
//! everything that reads or writes the map model's block) are ported by the
//! rest of that plan.

use crate::actors::framework::world::{
    AssetRef, MeshGroupsRef, ModelSectionRef, PointLightGridRef, TextureBlockRef, VertexBufferRef,
    ZoneSetRef,
};
use bt_core::math::vec3::IntVec3;
use bt_render::model::settings::ModelPointsHandle;

/// A layer's vertex effects (4d L6, `world::scene`'s vertex-effect module).
/// **Provisional declaration of wave 4b's step K0-D** (R-field): the owner is
/// 4d's leaf, which completes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VertexEffects {}

/// The map sections' state (`MapModel` +0x68 to +0x83; 4d L7
/// `scene_map_sections`). **Provisional declaration of wave 4b's step K0-D**
/// (R-leaf, P4-04: Q-4dL7-7, Q-4dL7-26): the owner is 4d's leaf, which
/// completes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapSections {}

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
