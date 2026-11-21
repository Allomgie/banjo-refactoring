//! The map tint's fade (`D_8012AA20`, `core2/1E9F060.c`): the colour the map is
//! drawn with and how it changes over time.
//!
//! Skeleton of wave 4b's step K0-D: the record `g1/scene_map.md` T10, which
//! [`Scene::tint`](super::Scene::tint) holds. The functions (F38 to F42) are
//! ported by the rest of that plan.

/// T10 \[fixed\]. The map tint's fade (`D_8012AA20`, 0x12 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapTintFade {
    /// +0x00.
    pub time_left: f32,
    /// +0x04.
    pub duration: f32,
    /// +0x08: the tint now.
    pub colour: [u8; 3],
    /// +0x0B.
    pub target: [u8; 3],
    /// +0x0E.
    pub start: [u8; 3],
    /// +0x11 \[O1: every writer stores 0 or 1, the one reader tests it\].
    pub active: bool,
}
