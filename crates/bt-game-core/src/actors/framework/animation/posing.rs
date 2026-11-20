//! The two helpers that pose vertices or bones outside the draw
//! (`core2/1EDB4D0.c`, `animation.md` C34, C35, F36, F37). Step K0-g1 ports
//! `func_8010262C` ([`bone_overrides_of`]); the rest step ports
//! `func_80102204` ([`pose_vertices_now`]).
//!
//! - **\[A\]** [`pose_vertices_now`] needs a model: an actor whose marker has
//!   no model asset makes the original read through NULL, and the port
//!   panics with a message of its own (glitch candidate).
//! - **\[E\]** The original ends by setting the draw's bone-matrix variant and
//!   bone matrices to 0 (`func_800DF41C(0)`, `func_800DF72C(0)`).
//!   [`ModelRenderWorld::set_bone_matrix_variant`] takes a pose buffer, which
//!   cannot be 0, so the first is the method of [`ClearBoneMatrixVariant`],
//!   a trait of this unit (step R-D declared no way to clear the variant).

use crate::actors::framework::animation::pool::with_controller;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::model::model_of;
use crate::actors::framework::resources::ResourceWorld;
use crate::actors::framework::vertices::{other_vertices_for, vertices_for};
use crate::actors::framework::world::{ActorWorld, BoneOverridesRef, ModelRenderWorld};
use bt_assets::model::Section;

/// Clearing the draw's bone-matrix variant. A new trait of the rest step of
/// the animation unit: `func_800DF41C` with the argument 0 has no method on
/// [`ModelRenderWorld`], whose
/// [`set_bone_matrix_variant`](ModelRenderWorld::set_bone_matrix_variant)
/// takes a pose buffer. The owner is the model-draw unit (`model_draw.md`),
/// which should fold this method into [`ModelRenderWorld`] at integration.
pub trait ClearBoneMatrixVariant {
    /// Sets the pose variant of the next draw to none (`func_800DF41C` with
    /// the argument 0).
    fn clear_bone_matrix_variant(&mut self);
}

/// The list of bone overrides of a marker's bone matrices, made if the matrices
/// have none, reset and set to full weight; `None` when the marker has no
/// bone matrices or the capacity is 0 (no up-call is made then).
///
/// The original looks the matrices up by their handle (`func_800AE080`; the
/// up-calls take the id) and creates a list with `func_800E09B8`, sets it on
/// the matrices with `func_800AE6FC` and gets it with `func_800E0A28`; the
/// port's [`ModelRenderWorld::new_bone_overrides`] does the three.
#[doc(alias = "func_8010262C")]
pub fn bone_overrides_of<W>(
    world: &mut W,
    marker: MarkerId,
    capacity: u32,
) -> Option<BoneOverridesRef>
where
    W: ActorWorld + ModelRenderWorld,
{
    let matrices = world.markers().get(marker).bone_matrices;
    let matrices = matrices.filter(|_| capacity != 0)?;
    let overrides = match world.bone_overrides(Some(matrices)) {
        Some(overrides) => overrides,
        None => world.new_bone_overrides(matrices, capacity as i32),
    };
    world.reset_bone_overrides(overrides);
    world.set_bone_override_weight(overrides, 1.0);
    Some(overrides)
}

/// Poses the vertices of the actor's model from its animation controller now,
/// outside the draw: the controller evaluates, the matrices of the draw
/// settings are rebuilt from its current pose over the model's skeleton, the
/// vertices the actor is drawn from are posed by the skinning section and, for
/// an actor that alternates its two buffers (territory bit 24), the other
/// buffer too. The draw's bone-matrix variant and bone matrices are cleared
/// afterwards. An actor without a controller, or whose controller's slot of
/// the pool holds none, is left as it is.
///
/// # Panics
///
/// If the actor has a controller and no marker, or the marker has no model
/// asset (the original reads through NULL: glitch candidate, "pose_vertices_now:
/// the actor has no model").
#[doc(alias = "func_80102204")]
pub fn pose_vertices_now<W>(world: &mut W, actor: ActorIndex)
where
    W: ResourceWorld + ClearBoneMatrixVariant,
{
    let Some(id) = world.actors().get(actor).animation else {
        return;
    };
    if world.animations().get(Some(id)).is_none() {
        return;
    }
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("pose_vertices_now: the actor has no marker");
    let model = model_of(world, marker).expect("pose_vertices_now: the actor has no model");
    let pose = with_controller(world, id, |controller, cache, world| {
        controller.evaluate(cache, world);
        controller.current_pose(cache, world)
    });
    let vertices = vertices_for(world, actor, Some(model));
    let skinning = world.model_section(model, Section::AtOffset28);
    let skeleton = world.model_section(model, Section::Skeleton);
    world.update_settings_matrices(skeleton, pose);
    world.pose_vertices(skinning, vertices);
    if world.actors().get(actor).territory.alternates() {
        let other = other_vertices_for(world, actor, Some(model));
        world.pose_vertices(skinning, other);
    }
    world.clear_bone_matrix_variant();
    world.set_bone_matrices(None);
}
