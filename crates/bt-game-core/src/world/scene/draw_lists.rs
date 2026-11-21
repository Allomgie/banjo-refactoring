//! The seven draw lists of a frame's props and what fills and draws them
//! (`D_80132E80`, `D_80132E9C`, `core2/1EAB4D0.c`).
//!
//! Skeleton of wave 4b's step K0-D: the record `g1/scene_draw.md` T1, an entry
//! of a list, which [`Scene::draw_lists`](super::Scene::draw_lists) holds. The
//! functions (F2 to F8) are ported by the rest of that plan.

use crate::actors::framework::props::CubePropRef;

/// T1 \[fixed, 4b\]. An entry of a draw list (8 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawEntry {
    /// +0x00 \[O14\].
    pub prop: CubePropRef,
    /// +0x04: the squared whole-unit distance to the reference, wrapped to 32 bits.
    pub distance_squared: i32,
}
