//! The composite queries of the interface (plan `4c/g1/api_by_slot.md` C4, C7, C10).
//!
//! Declared by wave 4c's step K0-D as an empty file. Wave 4c's step K0-E ports
//! [`extent_bounds_of`] (`func_800F5950`), which K0-a deferred for want of a constructible
//! roster; the other queries are later steps'.

use crate::actors::player::PlayerSlot;
use crate::actors::player::lifecycle::LifecycleWorld;

/// The vertical extent of a player and its radius: top, bottom, radius (O6: returned). The
/// cylinder comes from [`LifecycleWorld::extent`]: its centre is the middle, its height the span.
#[doc(alias = "func_800F5950")]
pub fn extent_bounds_of<W: LifecycleWorld>(world: &mut W, player: PlayerSlot) -> (f32, f32, f32) {
    let extent = world.extent(player);
    let half = extent.height * 0.5;
    (
        half + extent.centre_y,
        extent.centre_y - half,
        extent.radius,
    )
}
