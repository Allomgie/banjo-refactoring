//! `su/baddie/3d.c` (vertical casts): wave 4a, group 3 (`search_links.md`,
//! row C24).
//!
//! A cast from above to below a position against the map's collision, which
//! gives the height of the hit. The two entry points differ only in the mask
//! of triangle flags the cast ignores, so the port has one function,
//! [`height_between`], with the filter as an argument (the plan's F31, merged;
//! the specification has both entries, each with its filter).
//!
//! - `subaddie3d_entrypoint_0` is [`height_between`] with
//!   [`ProbeFilter::GROUND`] (the floor and solid geometry);
//! - `subaddie3d_entrypoint_1` is [`height_between`] with
//!   [`ProbeFilter::SURFACE`] (the water and material triangles; the name is
//!   Q-g3-26's, assumed).
//!
//! **Equivalence decisions.** The height is written (returned) on a hit only;
//! it is the height of the hit point the cast leaves in its end point.

use crate::actors::framework::world::SpatialWorld;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

/// The filter of a cast: the triangle flags the query ignores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProbeFilter(pub u32);

impl ProbeFilter {
    /// The mask of `subaddie3d_entrypoint_0`: floor and solid collision.
    pub const GROUND: ProbeFilter = ProbeFilter(0x20020);
    /// The mask of `subaddie3d_entrypoint_1`: water and material
    /// collision.
    pub const SURFACE: ProbeFilter = ProbeFilter(0x1F00);
}

/// The height of the first hit of a cast from `above` to `below` (offsets of
/// the point's height) at a point's position, with a filter; `None` for a
/// miss.
#[doc(alias = "subaddie3d_entrypoint_0")]
#[doc(alias = "subaddie3d_entrypoint_1")]
pub fn height_between<W: SpatialWorld>(
    world: &mut W,
    point: &Vec3,
    above: f32,
    below: f32,
    filter: ProbeFilter,
) -> Option<f32> {
    let mut from = *point;
    from.y += above;
    let mut to = *point;
    to.y += below;
    let mut normal = Vec3::default();
    world
        .map_segment_hit(&from, &mut to, &mut normal, SurfaceFlags(filter.0))
        .map(|_| to.y)
}
