//! The actor's model: its ids, its asset and the hold on it
//! (`core2/1EDCA30.c`): wave 4a, group 1 (`model_draw.md`, §6: `set_model`,
//! `model_of`, `cached_model_of`, `model_cached`, the asset readers and the
//! hold).
//!
//! Step K0-g1 ports `func_80103964` and `func_80103AE4`
//! ([`model_asset_of`], identical bodies), `func_801039A4` and
//! `func_80103AA0` ([`cached_model_of`]: the second only calls the first),
//! and `func_80103D48` and `func_80103D70` ([`set_model_hold`]: they differ
//! in the constant). Step K1 ports `func_80103140` ([`set_model`]),
//! `func_801032B0` ([`set_model_keeping_animation`]) and `func_801039E4`
//! ([`model_of`]; `func_80103938`, the release of the floor record, is
//! [`release_floor`]). The rest of the unit (step R-model-draw) ports
//! `func_80103AC0` ([`model_cached`]); step bridge-B3 of wave 4a switched the
//! actor manager's call (it asked the bridge's `PendingFramework::model_cached`
//! before; D-4a-5).
//!
//! - **\[E\]** The model id of the marker has two values for "no model", 0 and
//!   0xFFFF ([`Marker::has_model`](super::markers::Marker::has_model)); the
//!   readers return `None` for both without asking the asset cache.
//! - **\[D\]** `func_801039A4` and `func_80103AA0` have no `return` in the C of
//!   the second, which only calls the first and leaves its result in the
//!   result register; the port returns it.

use super::animation::pool::release_animation;
use super::array::ActorIndex;
use super::floor::release_floor;
use super::kit::custom_hits::{custom_hits_table, use_custom_hits};
use super::markers::MarkerId;
use super::metrics::measure_model;
use super::resources::{ResourceWorld, acquire_resources, release_resources, resources_changed};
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

/// Whether the asset cache holds the actor's model (the model id is asked of
/// the marker as it is, with no test for the ids that mean no model).
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
#[doc(alias = "func_80103AC0")]
pub fn model_cached<W>(world: &mut W, actor: ActorIndex) -> bool
where
    W: ActorWorld + ModelWorld,
{
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let id = world.markers().get(marker).model;
    world.asset_cached(id)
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

/// The model asset of a marker, loaded into the cache and made ready: holds
/// the asset, acquires the actor's resources, and the first time (the
/// behaviour's hits-set-up bit is clear and the marker has no custom hits) sets
/// up the custom hits of a prop that is a model with hit volumes. `None`
/// for a marker without a model asset (no call is made then).
///
/// The acquisition of the resources asks for the model again: the two call
/// each other (see [`resources`](super::resources)).
///
/// # Panics
///
/// If the marker has no prop or actor where the original reads through it.
#[doc(alias = "func_801039E4")]
pub fn model_of<W: ResourceWorld>(world: &mut W, marker: MarkerId) -> Option<AssetRef> {
    let model = model_asset_of(world, marker)?;
    let actor = world.actors().of_marker(world.markers(), marker);
    set_model_hold(world, actor, true);
    acquire_resources(world, actor);
    if !world.actors().get(actor).behaviour.hits_set_up()
        && world.markers().get(marker).custom_hits.is_none()
    {
        let prop = world
            .markers()
            .get(marker)
            .prop
            .expect("a marker in the grid has its prop");
        if world.framework().props.prop(prop).flags.is_model() && world.model_has_hit_volumes(model)
        {
            use_custom_hits(world, actor, custom_hits_table());
        }
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_hits_set_up(true);
    }
    set_model_hold(world, actor, false);
    Some(model)
}

/// Changes the model and the animation asset of an actor's marker, releasing
/// what the old ones gave it, and returns the old model id. Nothing happens
/// when both ids are the same. Otherwise the actor's resources and floor record
/// are released, its hits-set-up bit, the marker's custom hits, its measured
/// metrics and the marker's cached radius cleared, and its controller released;
/// the ids are stored and the prop marked as a model (if the model's asset type
/// is 0); the model is measured, and an actor that had resources and has
/// none now gets the new model loaded (which acquires them).
///
/// # Panics
///
/// If the actor has no marker or prop where the original reads through it,
/// and as [`measure_model`].
#[doc(alias = "func_80103140")]
pub fn set_model<W: ResourceWorld>(
    world: &mut W,
    actor: ActorIndex,
    model: u16,
    animation: u16,
) -> u16 {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let (old_model, old_animation) = {
        let marker = world.markers().get(marker);
        (marker.model, marker.animation)
    };
    if old_model == model && old_animation == animation {
        return old_model;
    }
    let had_resources = world.actors().get(actor).territory.resources_acquired();
    release_resources(world, actor);
    release_floor(world.framework_mut(), actor);
    {
        let this = world.actors_mut().get_mut(actor);
        this.behaviour.set_hits_set_up(false);
    }
    world.markers_mut().get_mut(marker).custom_hits = None;
    {
        let this = world.actors_mut().get_mut(actor);
        this.vertex_radius = 0;
        this.vertex_draw_radius = 0;
        this.model_radius = 0;
    }
    world.markers_mut().get_mut(marker).set_cached_radius(0);
    if world.actors().get(actor).animation.is_some() {
        release_animation(world, actor);
    }
    let asset_type = world.asset_type(model);
    {
        let marker = world.markers_mut().get_mut(marker);
        marker.model = model;
        marker.animation = animation;
    }
    let prop = world
        .markers()
        .get(marker)
        .prop
        .expect("a marker in the grid has its prop");
    world
        .framework_mut()
        .props
        .update_prop(prop, |entry| entry.flags.set_is_model(asset_type == 0));
    if asset_type == 0 {
        measure_model(world, actor);
    }
    resources_changed(actor);
    if had_resources && !world.actors().get(actor).territory.resources_acquired() && asset_type == 0
    {
        model_of(world, marker);
        let id = world.markers().get(marker).model;
        world.end_asset_use(id);
    }
    old_model
}

/// As [`set_model`], with the actor's controller kept: its handle is
/// saved, cleared for the change, and put back; a controller the change made
/// (the new model's) is released first.
///
/// # Panics
///
/// As [`set_model`].
#[doc(alias = "func_801032B0")]
pub fn set_model_keeping_animation<W: ResourceWorld>(
    world: &mut W,
    actor: ActorIndex,
    model: u16,
    animation: u16,
) -> u16 {
    let saved = world.actors().get(actor).animation;
    world.actors_mut().get_mut(actor).animation = None;
    let old = set_model(world, actor, model, animation);
    if world.actors().get(actor).animation.is_some() {
        release_animation(world, actor);
    }
    world.actors_mut().get_mut(actor).animation = saved;
    old
}
