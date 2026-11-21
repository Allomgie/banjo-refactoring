//! The collision queries the game asks: a segment with a margin, the short
//! sweep, the vertical probes and the surface kinds (`core2/1ED3F10.c`,
//! `func_800FAB50` and its neighbours).
//!
//! Skeleton of wave 4b's step K0-D: the records `g2/collision_resolve.md` T3 to
//! T5. [`SurfaceKinds`] is the ROM table `D_8011A930` (R-1.10, loaded by
//! `bt_game`), which [`Collision::surface_kinds`](super::Collision::surface_kinds)
//! holds; [`GroundHit`] is the record of a vertical probe, which
//! [`CollisionWorld::probe`](super::CollisionWorld::probe) returns. The functions
//! (F1 to F18) are ported by the rest of that plan.

use crate::actors::framework::world::AssetRef;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

/// T3 \[fixed, O2: the kinds come from a ROM table; the code names three\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SurfaceKind(pub i32);

impl SurfaceKind {
    /// No material bits.
    pub const NONE: Self = Self(0);
    /// A material the table does not list.
    pub const UNLISTED: Self = Self(1);
    /// Flag bit 17 (water, N3).
    pub const WATER: Self = Self(4);
}

/// T4 \[fixed: ROM content, R-1.10\]. `D_8011A930`: material bits → kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurfaceKinds(pub Vec<(u32, SurfaceKind)>);

/// T5 \[fixed\]. The result of a vertical probe (0x1C bytes, `GroundHit` of
/// `core2/1E9F060.c`): 4c's ground tracker holds several.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroundHit {
    /// +0x00.
    pub normal: Vec3,
    /// +0x0C: the hit point's y, or the end of the probe.
    pub height: f32,
    /// +0x10: the triangle's flags, empty without a hit.
    pub flags: SurfaceFlags,
    /// +0x14: cleared by every probe; no reader found (Q-4b2-12).
    pub reserved: u16,
    /// +0x16: not written by the probe; the tracker clears it (4c names it).
    pub spare: u16,
    /// +0x18 \[O4\].
    pub owner: Option<AssetRef>,
}
