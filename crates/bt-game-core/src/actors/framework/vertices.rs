//! The vertex lists of an actor's model (`core2/1EDCA30.c`): wave 4a, group 1
//! (`model_draw.md`, §6: `vertices_of`, `vertices_for` and their neighbours).
//!
//! Step K0-g1 ported `func_80103B24` ([`instance_or_model_vertices`]; public
//! so that the oracle has an entry point). Step K1 ports `func_80103BF0`
//! ([`loaded_vertices`]), `func_80103C94` ([`vertices_of`]), `func_80103CDC`
//! ([`vertices_for`]), `func_80103D00` ([`other_vertices_for`]) and
//! `func_80103D24` ([`other_vertices_of`]).
//!
//! The rest of the unit (step R-model-draw) ports `func_80103BBC`
//! ([`cached_vertices_of`]) and `func_80103CB8` ([`vertices_with`]).
//!
//! - **\[E\]** The `flip` argument of the original is an `int` whose value is
//!   exclusive-or'ed with the actor's current buffer bit; its callers pass 0
//!   or 1, and the port takes a `bool` (O5: a narrowed domain, the callers are
//!   in `core2/1EDCA30.c`).

use super::array::ActorIndex;
use super::model::{cached_model_of, model_asset_of};
use super::world::{ActorWorld, AssetRef, ModelRenderWorld, ModelWorld, VertexBufferRef};

/// The vertex list an actor is drawn from: the buffer of its vertex instance
/// (the one in use, or the other with `other_buffer`, for an instance with two
/// buffers; the first for one with a single buffer), else the list of the
/// model. `None` without a model.
#[doc(alias = "func_80103B24")]
pub fn instance_or_model_vertices<W>(
    world: &mut W,
    actor: ActorIndex,
    other_buffer: bool,
    model: Option<AssetRef>,
) -> Option<VertexBufferRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    let model = model?;
    let this = world.actors().get(actor);
    let (instance, territory) = (this.vertex_instance, this.territory);
    if territory.alternates() && instance.is_some() {
        let buffer = territory.current_buffer() ^ u32::from(other_buffer);
        return world.instance_buffer(instance, buffer);
    }
    if territory.has_single_buffer() && instance.is_some() {
        return world.instance_buffer(instance, 0);
    }
    Some(world.model_vertices(model))
}

/// As [`instance_or_model_vertices`], with the model loaded when none is
/// given, and without the test of the instance for none: with two buffers
/// the instance's buffer in use (or the other), with a single buffer its
/// first, else the model's list. `None` without a model.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
#[doc(alias = "func_80103BF0")]
pub fn loaded_vertices<W>(
    world: &mut W,
    actor: ActorIndex,
    other_buffer: bool,
    model: Option<AssetRef>,
) -> Option<VertexBufferRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    let model = match model {
        Some(model) => model,
        None => {
            let marker = world
                .actors()
                .get(actor)
                .marker
                .expect("the actor has a marker");
            model_asset_of(world, marker)?
        }
    };
    let this = world.actors().get(actor);
    let (instance, territory) = (this.vertex_instance, this.territory);
    if territory.alternates() {
        let buffer = territory.current_buffer() ^ u32::from(other_buffer);
        return world.instance_buffer(instance, buffer);
    }
    if territory.has_single_buffer() {
        return world.instance_buffer(instance, 0);
    }
    Some(world.model_vertices(model))
}

/// The vertex list the actor is drawn from, for a model that is in the asset
/// cache already ([`cached_model_of`]; `None` for a model that is not, or for
/// a marker without one), by [`instance_or_model_vertices`] (the buffer in
/// use).
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
#[doc(alias = "func_80103BBC")]
pub fn cached_vertices_of<W>(world: &mut W, actor: ActorIndex) -> Option<VertexBufferRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let model = cached_model_of(world, marker);
    instance_or_model_vertices(world, actor, false, model)
}

/// The vertex list the actor is drawn from, the model loaded
/// ([`loaded_vertices`], the buffer in use).
#[doc(alias = "func_80103C94")]
pub fn vertices_of<W>(world: &mut W, actor: ActorIndex) -> Option<VertexBufferRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    loaded_vertices(world, actor, false, None)
}

/// The vertex list of a given model the actor is drawn from, the model
/// loaded when none is given ([`loaded_vertices`], the buffer in use).
#[doc(alias = "func_80103CB8")]
pub fn vertices_with<W>(
    world: &mut W,
    actor: ActorIndex,
    model: Option<AssetRef>,
) -> Option<VertexBufferRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    loaded_vertices(world, actor, false, model)
}

/// The other buffer of the actor's vertex instance, the model loaded
/// ([`loaded_vertices`]).
#[doc(alias = "func_80103D24")]
pub fn other_vertices_of<W>(world: &mut W, actor: ActorIndex) -> Option<VertexBufferRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    loaded_vertices(world, actor, true, None)
}

/// The vertex list of a given model the actor is drawn from
/// ([`instance_or_model_vertices`], the buffer in use).
#[doc(alias = "func_80103CDC")]
pub fn vertices_for<W>(
    world: &mut W,
    actor: ActorIndex,
    model: Option<AssetRef>,
) -> Option<VertexBufferRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    instance_or_model_vertices(world, actor, false, model)
}

/// The other buffer of the actor's vertex instance for a given model
/// ([`instance_or_model_vertices`]).
#[doc(alias = "func_80103D00")]
pub fn other_vertices_for<W>(
    world: &mut W,
    actor: ActorIndex,
    model: Option<AssetRef>,
) -> Option<VertexBufferRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    instance_or_model_vertices(world, actor, true, model)
}
