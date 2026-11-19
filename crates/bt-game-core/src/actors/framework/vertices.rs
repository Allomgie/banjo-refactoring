//! The vertex lists of an actor's model (`core2/1EDCA30.c`): wave 4a, group 1
//! (`model_draw.md`, §6: `vertices_of`, `vertices_for` and their neighbours).
//!
//! Step K0-g1 ports `func_80103B24` ([`instance_or_model_vertices`]). The
//! plan makes it private; it has no caller until the next step, and the oracle
//! needs an entry point, so it is public until then (see the report's
//! deviations).
//!
//! - **\[E\]** The `flip` argument of the original is an `int` whose value is
//!   exclusive-or'ed with the actor's current buffer bit; its callers pass 0
//!   or 1, and the port takes a `bool` (O5: a narrowed domain, the callers are
//!   in `core2/1EDCA30.c`).

use super::array::ActorIndex;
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
