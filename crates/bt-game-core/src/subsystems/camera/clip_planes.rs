//! The clip planes of a camera: the six probes that keep the near plane
//! clear of walls (`core2/1EED8E0.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g3/controller.md` T6 and T7,
//! which [`Camera::clip`](super::controller::Camera::clip) holds. The functions
//! are ported by the rest of that plan.

use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

// `func_801150F8` (the free) is the drop of the `Option` [D-20];
// `func_80115324` (defrag) is dropped.

// =================================================================== clip planes (1EED8E0)

/// The number of probe records: six directions in a ring and the stored
/// triangle's.
pub const PROBE_COUNT: usize = 7;

/// The ring's length: the record after it holds the stored triangle.
pub const PROBE_RING: usize = 6;

/// T6 \[fixed\]. The clip planes of a camera (`heap_alloc` by `func_80114BD4`,
/// 0x9C bytes) [D-20: inline in `Camera`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipPlanes {
    /// +0x00: the next ring record (0 to 5).
    pub ring_position: i16,
    /// +0x02: every hit so far is a wall of water or a wall \[O1\].
    pub near_wall: bool,
    /// +0x03: a triangle is stored this frame \[O1\].
    pub has_triangle: bool,
    /// +0x04: the override lasts one frame \[O1\].
    pub override_once: bool,
    /// +0x08: the near plane's override; 0 is none.
    pub near_override: f32,
    /// +0x0C, +0x10.
    pub near: f32,
    pub far: f32,
    /// +0x14: the stored triangle's vertices, +0x38 its flags, +0x3C its
    /// normal (`store_triangle`).
    pub triangle: [Vec3; 3],
    pub triangle_flags: SurfaceFlags,
    pub triangle_normal: Vec3,
    /// +0x48: the probe records, 12 bytes each.
    pub probes: [ProbeRecord; PROBE_COUNT],
}

/// T7 \[fixed\]. A probe's record.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProbeRecord {
    /// +0: the surface's flags, 0 for no hit.
    pub flags: SurfaceFlags,
    /// +4: the distance, -1 for no hit.
    pub distance: f32,
    /// +8: \[O1: stored 0/1, tested\].
    pub valid: bool,
}
