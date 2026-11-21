//! The clip planes of a camera: the six probes that keep the near plane
//! clear of walls (`core2/1EED8E0.c`).
//!
//! The records `g3/controller.md` T6 and T7, which
//! [`Camera::clip`](super::controller::Camera::clip) holds.
//!
//! Ported here (wave 4b, step K0-camera-b): the block's creation
//! ([`ClipPlanes::new`], `func_80114BD4`), its small accessors and stores
//! ([`ClipPlanes::nearest_probe`], [`ClipPlanes::near_and_far`],
//! [`ClipPlanes::store_triangle`]: `func_80113FF0`, `func_80114C9C`,
//! `func_80114CF4`) and the two probes of the walls that only ask the view
//! ([`probe_end`], [`lower_to_sphere`]: `func_8011413C`, `func_801143A4`).
//! `func_80114C7C` (the free) is the drop of the field and `func_80114CD4`
//! (the defragmentation) is dropped: the block is inline in `Camera` and the
//! heap becomes Rust ownership (D-20). [`target_radius_factor`]
//! (`func_80114444`) takes the player's slot, which the plan's signature lacks
//! (D-4b-3: the original passes its own argument on to `func_800F5410`). The
//! rest of that plan's functions are ported by the rest of that plan.
//!
//! Equivalence decisions:
//! - The original's block comes from the heap and `func_80114BD4` does not
//!   write the near and far planes or the stored triangle; they are written
//!   before every read (C5), so the port starts them at 0.
//! - `func_8011413C` and `func_80114C9C` write through out-pointers; the port
//!   returns what they write (O6).

use crate::actors::framework::world::PlayerWorld;
use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::ViewWorld;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::{self, Vec3};
use bt_render::gfx::split_screen::ViewHandle;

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

/// The distance a probe record holds for no hit.
const NO_HIT_DISTANCE: f32 = -1.0;

/// The flag of a surface the camera does not keep (bit 18).
const IGNORED_SURFACE: SurfaceFlags = SurfaceFlags::CAMERA_IGNORED;

impl ClipPlanes {
    /// F30 \[fixed\]. The cleared state (ring 0, flags clear, no override,
    /// every record empty). \[D: the original has no return statement; the
    /// block's address stays in `$v0`, which the caller stores. The near, far
    /// and triangle are not set: written before every read (C5).\]
    #[doc(alias = "func_80114BD4")]
    pub fn new() -> Self {
        let empty = ProbeRecord {
            flags: SurfaceFlags(0),
            distance: NO_HIT_DISTANCE,
            valid: false,
        };
        ClipPlanes {
            ring_position: 0,
            near_wall: false,
            has_triangle: false,
            override_once: false,
            near_override: 0.0,
            probes: [empty; PROBE_COUNT],
            ..ClipPlanes::default()
        }
    }

    /// F31 \[fixed\]. The nearest valid record, `None` (-1) if none; the first
    /// of equal distances.
    #[doc(alias = "func_80113FF0")]
    pub fn nearest_probe(&self) -> Option<usize> {
        let mut nearest = None;
        let mut nearest_distance = NO_HIT_DISTANCE;
        for (index, record) in self.probes.iter().enumerate() {
            if record.valid && (nearest.is_none() || record.distance < nearest_distance) {
                nearest_distance = record.distance;
                nearest = Some(index);
            }
        }
        nearest
    }

    /// F32 \[fixed\]. The near and far plane \[O6: returned\].
    #[doc(alias = "func_80114C9C")]
    pub fn near_and_far(&self) -> (f32, f32) {
        (self.near, self.far)
    }

    /// F35 \[fixed\]. Stores a triangle the camera's collision hit (vertices,
    /// flags, normal; `has_triangle`) unless its flags have bit 18.
    #[doc(alias = "func_80114CF4")]
    pub fn store_triangle(&mut self, vertices: &[Vec3; 3], flags: SurfaceFlags, normal: &Vec3) {
        if flags.0 & IGNORED_SURFACE.0 != 0 {
            return;
        }
        for (stored, vertex) in self.triangle.iter_mut().zip(vertices) {
            vec3::copy(stored, vertex);
        }
        vec3::copy(&mut self.triangle_normal, normal);
        self.triangle_flags = flags;
        self.has_triangle = true;
    }
}

/// F36 \[fixed\]. The probe's end point: the view's edge ray `direction - 1`,
/// or its forward vector for 0, scaled to `length` \[O6: returned\].
#[doc(alias = "func_8011413C")]
pub fn probe_end<W: ViewWorld>(
    world: &mut W,
    view: ViewHandle,
    length: f32,
    direction: i32,
) -> Vec3 {
    let mut end = if direction != 0 {
        world.view_edge_ray(view, direction - 1)
    } else {
        world.view_forward(view)
    };
    vec3::scale_assign(&mut end, length);
    end
}

/// F38 \[fixed\]. Lowers `nearest` to a visible sphere's distance along the
/// view (the distance from the view's position along its forward vector,
/// less the radius), when that is nearer; returns whether it did.
#[doc(alias = "func_801143A4")]
pub fn lower_to_sphere<W: ViewWorld>(
    world: &mut W,
    view: ViewHandle,
    centre: &Vec3,
    radius: f32,
    nearest: &mut f32,
) -> bool {
    let (position, forward) = world.view_position_and_forward(view);
    let mut to_centre = Vec3::default();
    vec3::subtract(&mut to_centre, centre, &position);
    let distance = vec3::dot(&to_centre, &forward) - radius;
    if distance < *nearest && world.view_sphere_visible(view, centre, radius) {
        *nearest = distance;
        return true;
    }
    false
}

/// The transformation of the Mumbo player (the value `func_800F5410` answers
/// that makes the radius larger).
const MUMBO_TRANSFORMATION: i32 = 0xD;

/// F39 \[fixed, D-4b-3\]. The radius factor of another player's target: 1.1
/// for a player whose transformation is 0xD, 0.8 otherwise. \[D: the plan's
/// signature has no slot; the original passes its own argument on to
/// `func_800F5410`, so the slot decides.\]
#[doc(alias = "func_80114444")]
pub fn target_radius_factor<W: PlayerWorld>(world: &mut W, slot: PlayerSlot) -> f32 {
    if world.player_transformation(slot) == MUMBO_TRANSFORMATION {
        1.1
    } else {
        0.8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_block_is_cleared_with_every_record_empty() {
        let planes = ClipPlanes::new();
        assert_eq!(planes.ring_position, 0);
        assert!(!planes.has_triangle && !planes.near_wall && !planes.override_once);
        assert_eq!(planes.near_override, 0.0);
        for record in planes.probes {
            assert_eq!(record.flags, SurfaceFlags(0));
            assert_eq!(record.distance, -1.0);
            assert!(!record.valid);
        }
        assert_eq!(planes.nearest_probe(), None);
    }

    #[test]
    fn the_nearest_probe_is_the_first_of_the_nearest_valid_records() {
        let mut planes = ClipPlanes::new();
        for (index, distance, valid) in [
            (1, 40.0, true),
            (2, 10.0, true),
            (3, 10.0, true),
            (4, 1.0, false),
        ] {
            planes.probes[index].distance = distance;
            planes.probes[index].valid = valid;
        }
        assert_eq!(planes.nearest_probe(), Some(2));
    }

    #[test]
    fn a_triangle_the_camera_ignores_is_not_stored() {
        let mut planes = ClipPlanes::new();
        let triangle = [
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(4.0, 5.0, 6.0),
            Vec3::new(7.0, 8.0, 9.0),
        ];
        let normal = Vec3::new(0.0, 1.0, 0.0);
        planes.store_triangle(&triangle, SurfaceFlags(0x4_0001), &normal);
        assert_eq!(planes, ClipPlanes::new());
        planes.store_triangle(&triangle, SurfaceFlags(0x1), &normal);
        assert!(planes.has_triangle);
        assert_eq!(planes.triangle, triangle);
        assert_eq!(planes.triangle_normal, normal);
        assert_eq!(planes.triangle_flags, SurfaceFlags(0x1));
    }

    #[test]
    fn the_near_and_far_planes_are_returned_in_that_order() {
        let planes = ClipPlanes {
            near: 2.0,
            far: 9.0,
            ..ClipPlanes::new()
        };
        assert_eq!(planes.near_and_far(), (2.0, 9.0));
    }
}
