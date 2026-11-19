//! The cube grid, triangle-mesh queries, the nearest-prop search and the world
//! bounds.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::world::spatial` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

/// The flags of a collision triangle, and the mask of flags a query skips.
///
/// **Provisional declaration of wave 4a's step K0-D.** The owner is 4b's
/// group 1 (`world::spatial`, T11, which names the bits); 4a's floor probes
/// and the custom hits pass the actor's collision filter as the mask and
/// read the flags of a hit. 4b completes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurfaceFlags(pub u32);

/// A triangle of a model's collision list (0xC bytes).
///
/// **Provisional declaration of wave 4a's step K0-D** (owner: 4b's group 1,
/// T12, which names `unknown_06`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionTriangle {
    /// The indices of the three vertices in the model's vertex list (+0x00).
    pub vertices: [u16; 3],
    /// The halfword at +0x06 (4b's group 1 names it).
    pub unknown_06: i16,
    /// The triangle's flags (+0x08).
    pub flags: SurfaceFlags,
}

/// What a query of the map's or a model's collision hit: a copy of the
/// triangle and its index in its collision list (O14).
///
/// **Provisional declaration of wave 4a's step K0-D** (owner: 4b's group 1,
/// T13).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriangleHit {
    /// The triangle's index in its collision list.
    pub index: u32,
    /// The triangle.
    pub triangle: CollisionTriangle,
}
