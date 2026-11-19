//! The lifecycle of an actor's resources by kind flags (`core2/1EDCA30.c`):
//! wave 4a, group 1 (`model_draw.md`, §6: `acquire_resources`,
//! `release_resources`, `resources_changed` and their helpers).
//!
//! Step K0-g1 ported `func_80103930` ([`resources_changed`]); step K1 ports
//! `func_80103508` ([`acquire_resources`]) and `func_8010381C`
//! ([`release_resources`]), and declares the bound bundle [`ResourceWorld`]
//! (T1 of the plan).
//!
//! - **\[E\]** The acquisition calls the model's load (`model_of`, which acquires
//!   the resources) and the model's load calls the acquisition: the inner
//!   call runs the whole acquisition (the bit is still clear) and sets the
//!   bit; the outer call then goes on with every field filled, so each "only
//!   if empty" test fails, but the steps without such a test run again (the
//!   metrics' test, the animation asset's load, the recolourings, the
//!   asset's free, the bit and the message). The port keeps the recursion as
//!   it is; the two messages are behaviour.
//! - **\[G\]** A kind with an animation asset in the marker and no model
//!   asset has the original read the vertex list of the missing model (a
//!   NULL asset). Latent (the game's markers with an animation have their
//!   model); the port panics ("acquire_resources: an animation asset without
//!   a model asset").

use super::animation::playback::{AnimationIndex, play_animation};
use super::array::ActorIndex;
use super::floor::{acquire_floor, release_floor};
use super::kind::{KindFlag, actor_info};
use super::messages::{Message, send_message};
use super::model::{cached_model_of, model_of};
use super::world::{
    AnimationWorld, AssetRef, EngineWorld, MeshFxWorld, ModelRenderWorld, ModelWorld,
    PendingFramework, PhysicsWorld, RecolourSource,
};
use super::{
    animation::pool::release_animation,
    metrics::measure_model,
    vertices::{other_vertices_of, vertices_of},
};
use bt_core::math::color::IntRgb;
use bt_render::model::points::ModelPoints;

/// What acquiring and releasing an actor's resources can reach: the
/// animations, the models and their renderer, the mesh effects, the surface
/// attachments, and the bridge (the props and the groups not ported yet).
pub trait ResourceWorld:
    AnimationWorld
    + EngineWorld
    + ModelWorld
    + ModelRenderWorld
    + MeshFxWorld
    + PhysicsWorld
    + PendingFramework
{
}

impl<W> ResourceWorld for W where
    W: AnimationWorld
        + EngineWorld
        + ModelWorld
        + ModelRenderWorld
        + MeshFxWorld
        + PhysicsWorld
        + PendingFramework
{
}

/// Tells the actor's resources that something changed. The original does
/// nothing (an empty function with one argument).
#[doc(alias = "func_80103930")]
pub fn resources_changed(_actor: ActorIndex) {}

/// Acquires the actor's resources as its kind's flags say, then marks them
/// acquired and sends [`Message::RESOURCES_ACQUIRED`] with the model asset.
/// Nothing happens for an actor whose resources are acquired.
///
/// The steps are, in order: the model (cached or loaded), its metrics, the
/// marker's animation asset, the vertex instance with its recolourings, the
/// components of the kind's flags (point buffer, mesh effect, bone
/// matrices, surface attachment, the animation of the kind state, the floor
/// record); each only if its field is empty.
///
/// # Panics
///
/// If the actor has no marker or no kind, and as [`measure_model`]; and
/// for an animation asset without a model asset (see the module's
/// documentation).
#[doc(alias = "func_80103508")]
pub fn acquire_resources<W: ResourceWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.resources_acquired() {
        return;
    }
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let info = actor_info(world, actor);
    let model = match cached_model_of(world, marker) {
        Some(model) => Some(model),
        None => model_of(world, marker),
    };
    measure_model(world, actor);
    let animation = world.markers().get(marker).animation;
    let animation_asset = (animation != 0)
        .then(|| world.cached_asset(animation))
        .flatten();
    acquire_vertex_instance(world, actor, model, animation_asset);
    if world.markers().get(marker).points.is_none() && info.flags.has(KindFlag::HAS_POINT_BUFFER) {
        let points = world.add_model_points(ModelPoints::new());
        world.markers_mut().get_mut(marker).points = Some(points);
    }
    if world.actors().get(actor).mesh_fx.is_none() && info.flags.has(KindFlag::HAS_MESH_FX) {
        world.acquire_mesh_fx(actor);
    }
    if world.markers().get(marker).bone_matrices.is_none()
        && info.flags.has(KindFlag::HAS_BONE_MATRICES)
    {
        let matrices = world.new_bone_matrices();
        world.markers_mut().get_mut(marker).bone_matrices = matrices;
    }
    if world.actors().get(actor).surface_attachment.is_none()
        && info.flags.has(KindFlag::HAS_SURFACE_ATTACHMENT)
    {
        let attachment = world.acquire_surface_attachment();
        world.actors_mut().get_mut(actor).surface_attachment = attachment;
    }
    let this = world.actors().get(actor);
    if this.animation.is_none() && this.behaviour.starts_animated() {
        let state = this.territory.kind_state();
        play_animation(world, actor, AnimationIndex(state));
    }
    if world.actors().get(actor).floor.is_none() && info.flags.has(KindFlag::HAS_FLOOR_RECORD) {
        acquire_floor(world.framework_mut(), actor);
    }
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_resources_acquired(true);
    let argument = model.map_or(0, |asset| asset.0 as i32);
    send_message(world, actor, Message::RESOURCES_ACQUIRED, argument);
}

/// The vertex instance of an actor with one or two buffers or a variant
/// (made if the actor has none, with its tint if the components say so), and
/// the recolouring of its buffers from the animation asset, which is freed
/// afterwards (the part of [`acquire_resources`] between the metrics and the
/// components).
fn acquire_vertex_instance<W: ResourceWorld>(
    world: &mut W,
    actor: ActorIndex,
    model: Option<AssetRef>,
    animation_asset: Option<AssetRef>,
) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let this = world.actors().get(actor);
    let with_variant = this.presentation.has_instance_variant();
    let territory = this.territory;
    let buffers = if territory.alternates() {
        2
    } else {
        i32::from(territory.has_single_buffer())
    };
    if (with_variant || buffers != 0) && this.vertex_instance.is_none() {
        let tint: Option<IntRgb> = this.components.instance_is_tinted().then(|| this.tint_as());
        let (model_id, animation_id) = {
            let marker = world.markers().get(marker);
            (marker.model, marker.animation)
        };
        let instance = world.create_vertex_instance(
            model,
            model_id,
            buffers,
            with_variant,
            animation_id,
            tint.as_ref(),
        );
        world.actors_mut().get_mut(actor).vertex_instance = instance;
    }
    let Some(animation_asset) = animation_asset else {
        return;
    };
    let source = |world: &mut W, model: Option<AssetRef>| {
        world.model_vertices(
            model.expect("acquire_resources: an animation asset without a model asset"),
        )
    };
    if buffers >= 2 {
        let vertices = other_vertices_of(world, actor);
        let source = source(world, model);
        world.recolour_vertices(vertices, source, RecolourSource::Asset(animation_asset));
    }
    let vertices = vertices_of(world, actor);
    let source = source(world, model);
    world.recolour_vertices(vertices, source, RecolourSource::Asset(animation_asset));
    let animation_id = world.markers().get(marker).animation;
    world.free_asset(animation_id);
}

/// Releases the actor's resources, if they are acquired: the vertex
/// instance, the point buffer, the mesh effect, the bone matrices, the
/// surface attachment, the animation (of a kind that starts animated), the
/// floor record; then clears the bit and sends
/// [`Message::RESOURCES_RELEASED`].
///
/// # Panics
///
/// If the actor has no marker or no kind (for the message).
#[doc(alias = "func_8010381C")]
pub fn release_resources<W: ResourceWorld>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).territory.resources_acquired() {
        return;
    }
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    if let Some(instance) = world.actors().get(actor).vertex_instance {
        world.release_vertex_instance(instance);
        world.actors_mut().get_mut(actor).vertex_instance = None;
    }
    if let Some(points) = world.markers().get(marker).points {
        world.remove_model_points(points).free();
        world.markers_mut().get_mut(marker).points = None;
    }
    if world.actors().get(actor).mesh_fx.is_some() {
        world.release_mesh_fx(actor);
    }
    if let Some(matrices) = world.markers().get(marker).bone_matrices {
        world.free_bone_matrices(matrices);
        world.markers_mut().get_mut(marker).bone_matrices = None;
    }
    if let Some(attachment) = world.actors().get(actor).surface_attachment {
        world.release_surface_attachment(attachment);
        world.actors_mut().get_mut(actor).surface_attachment = None;
    }
    let this = world.actors().get(actor);
    if this.behaviour.starts_animated() && this.animation.is_some() {
        release_animation(world, actor);
    }
    if world.actors().get(actor).floor.is_some() {
        release_floor(world.framework_mut(), actor);
    }
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_resources_acquired(false);
    send_message(world, actor, Message::RESOURCES_RELEASED, 0);
}
