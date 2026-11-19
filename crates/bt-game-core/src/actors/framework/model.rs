//! The actor's model: its ids, its asset and the hold on it
//! (`core2/1EDCA30.c`): wave 4a, group 1 (`model_draw.md`, §6: `set_model`,
//! `model_of`, `cached_model_of`, `model_cached`, the asset readers and the
//! hold).
//!
//! Step K0-g1 ports `func_80103964` and `func_80103AE4`
//! ([`model_asset_of`], identical bodies), `func_801039A4` and
//! `func_80103AA0` ([`cached_model_of`]: the second only calls the first),
//! and `func_80103D48` and `func_80103D70` ([`set_model_hold`]: they differ
//! in the constant). The rest of the TU is later steps'.
//!
//! - **\[E\]** The model id of the marker has two values for "no model", 0 and
//!   0xFFFF ([`Marker::has_model`](super::markers::Marker::has_model)); the
//!   readers return `None` for both without asking the asset cache.
//! - **\[D\]** `func_801039A4` and `func_80103AA0` have no `return` in the C of
//!   the second, which only calls the first and leaves its result in the
//!   result register; the port returns it.

use super::array::ActorIndex;
use super::markers::MarkerId;
use super::world::{ActorWorld, AssetRef, ModelWorld};

/// The model asset of a marker, loaded into the asset cache on a miss;
/// `None` for a marker without a model.
#[doc(alias = "func_80103964")]
#[doc(alias = "func_80103AE4")]
pub fn model_asset_of<W>(world: &mut W, marker: MarkerId) -> Option<AssetRef>
where
    W: ActorWorld + ModelWorld,
{
    let marker = world.markers().get(marker);
    if !marker.has_model() {
        return None;
    }
    let id = marker.model;
    world.cached_asset(id)
}

/// The model asset of a marker if the asset cache holds it (and marks it as
/// used); `None` for a marker without a model.
#[doc(alias = "func_801039A4")]
#[doc(alias = "func_80103AA0")]
pub fn cached_model_of<W>(world: &mut W, marker: MarkerId) -> Option<AssetRef>
where
    W: ActorWorld + ModelWorld,
{
    let marker = world.markers().get(marker);
    if !marker.has_model() {
        return None;
    }
    let id = marker.model;
    world.asset_if_cached(id)
}

/// Holds the actor's model asset in the cache (`true`) or lets it go
/// (`false`). The model id is asked of the marker as it is: no test for the
/// ids that mean no model.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
#[doc(alias = "func_80103D48")]
#[doc(alias = "func_80103D70")]
pub fn set_model_hold<W>(world: &mut W, actor: ActorIndex, hold: bool)
where
    W: ActorWorld + ModelWorld,
{
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let id = world.markers().get(marker).model;
    world.hold_asset(id, hold);
}
