//! `su/baddie/skeleton.c` (bones and points of an actor's model): wave 4a,
//! group 1 (`presentation.md`). Step K1 ported `subaddieskeleton_entrypoint_4`
//! ([`point_buffer_of`]); the rest of the unit (part `draw`) ports
//! `subaddieskeleton_entrypoint_0` ([`bone_position`]), `_1`
//! ([`model_point`]), `_2` ([`drawn_point`]) and `_3`
//! ([`drawn_point_or_position`]).
//!
//! An actor's bone has a position in the world: the bone's position in the
//! model's pose (when the actor has a block of bone matrices with matrices,
//! that is, a posed model), else in the model's bind pose (the skeleton's
//! joints), scaled by the actor's scale, rotated by its rotation and moved to
//! its position. The points of a model are the positions its geometry stores
//! into the actor's point buffer while it is drawn ([`point_buffer_of`]);
//! they are readable only for an actor that was drawn in this frame.
//!
//! - **\[E\]** The original tests for a posed model with `func_800AE0D0`
//!   (the count of the block it was given, 0 for no block). The port's
//!   `ModelRenderWorld::bone_matrix_count` answers 1 for no block
//!   (`func_800AE0E8`), so [`bone_position`] asks only for an actor that has
//!   a block: a marker without one is not posed.
//! - **\[D\]** `subaddieskeleton_entrypoint_1`'s C signature takes one
//!   pointer, the assembly three arguments (an actor, a point's index and the
//!   place to copy it to); the port is the assembly's: the point of the
//!   actor's marker's buffer.
//! - **\[D\]** `subaddieskeleton_entrypoint_2` and `_3` take a *marker* where
//!   the C says `Unk80132ED0 *obj`: the actor is found from it.
//! - **\[G, glitch candidate\]** `bone_position` reads through NULL where
//!   the actor's marker has no model, or its model no skeleton section (the
//!   section lookup adds a field to the pointer it is given and the next call
//!   reads it). `model_point` reads through NULL where the marker has no
//!   point buffer; a point beyond the buffer reads the heap behind it
//!   ([`ModelPoints::get`] panics). The port panics with a message in each case.
//!
//! [`ModelPoints::get`]: bt_render::model::points::ModelPoints::get

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{KindFlag, kind_has};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::metrics::bone_matrices_of;
use crate::actors::framework::model::model_of;
use crate::actors::framework::resources::ResourceWorld;
use crate::actors::framework::world::{ActorWorld, EngineWorld};
use bt_assets::model::Section;
use bt_core::math::vec3::{Vec3, add, rotate_xyz, scale_assign};
use bt_render::model::settings::ModelPointsHandle;

/// The world position of a bone of the actor's model, or `None` for a model
/// without the bone. The bone's position comes from the actor's pose when
/// its marker has a block of bone matrices with matrices, else from the
/// skeleton's joints; it is scaled by the actor's scale, rotated by its
/// rotation (about x, then y, then z) and moved to the actor's position.
///
/// The model is asked for before the bone is looked up
/// ([`model_of`]: it is made ready, and held while the lookup runs).
///
/// # Panics
///
/// If the actor has no marker, if its marker has no model or its model no
/// skeleton section (the original reads through NULL: glitch candidate), and
/// as the rotation ([`rotate_xyz`]).
#[doc(alias = "subaddieskeleton_entrypoint_0")]
pub fn bone_position<W: ResourceWorld>(
    world: &mut W,
    actor: ActorIndex,
    bone: i32,
) -> Option<Vec3> {
    let matrices = bone_matrices_of(world.framework(), actor);
    let posed = matrices.is_some() && world.bone_matrix_count(matrices) != 0;
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let model = model_of(world, marker).expect(
        "skeleton::bone_position: the actor's marker has no model (the original reads through NULL)",
    );
    let skeleton = world.model_section(model, Section::Skeleton).expect(
        "skeleton::bone_position: the actor's model has no skeleton section (the original reads through NULL)",
    );
    let mut local = if posed {
        world.bone_position(matrices, Some(skeleton), bone)?
    } else {
        world.joint_position(skeleton, bone)?
    };
    let this = world.actors().get(actor);
    scale_assign(&mut local, this.scale);
    let mut rotated = Vec3::default();
    rotate_xyz(&mut rotated, &this.rotation, local.x, local.y, local.z);
    let mut position = Vec3::default();
    add(&mut position, &rotated, &this.position);
    Some(position)
}

/// The point `point` of the actor's marker's point buffer, as it is (no test
/// whether the actor was drawn).
///
/// # Panics
///
/// If the actor has no marker, if its marker has no point buffer (the
/// original reads through NULL: glitch candidate), and if `point` is beyond
/// the buffer (the original reads the heap behind it).
#[doc(alias = "subaddieskeleton_entrypoint_1")]
pub fn model_point<W: ActorWorld + EngineWorld>(world: &W, actor: ActorIndex, point: i32) -> Vec3 {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let buffer = world.markers().get(marker).points.expect(
        "skeleton::model_point: the actor's marker has no point buffer (the original reads through NULL)",
    );
    world.model_points(buffer).get(point)
}

/// The point `point` of the model of a marker's actor, if the actor was
/// drawn in this frame (its drawn-this-frame flag) and has a point buffer
/// ([`point_buffer_of`]); else `None`.
///
/// # Panics
///
/// If the marker's actor does not exist (the original reads through the NULL
/// vector), as [`point_buffer_of`], and if `point` is beyond the buffer.
#[doc(alias = "subaddieskeleton_entrypoint_2")]
pub fn drawn_point<W: ActorWorld + EngineWorld>(
    world: &mut W,
    marker: MarkerId,
    point: i32,
) -> Option<Vec3> {
    let actor = world.actors().of_marker(world.markers(), marker);
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return None;
    }
    let buffer = point_buffer_of(world, actor)?;
    Some(world.model_points(buffer).get(point))
}

/// As [`drawn_point`], but where it would answer `None` the answer is the
/// actor's position; the flag is whether the point is the model's.
///
/// # Panics
///
/// As [`drawn_point`].
#[doc(alias = "subaddieskeleton_entrypoint_3")]
pub fn drawn_point_or_position<W: ActorWorld + EngineWorld>(
    world: &mut W,
    marker: MarkerId,
    point: i32,
) -> (Vec3, bool) {
    let actor = world.actors().of_marker(world.markers(), marker);
    match drawn_point(world, marker, point) {
        Some(point) => (point, true),
        None => (world.actors().get(actor).position, false),
    }
}

/// The buffer of model points the actor's draw stores into: the marker's
/// own; for a marker without one, the shared buffer if the actor's kind has
/// the shared-points flag; else none.
///
/// # Panics
///
/// If the actor has no marker or (for a marker without a buffer) no kind.
#[doc(alias = "subaddieskeleton_entrypoint_4")]
pub fn point_buffer_of<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<ModelPointsHandle> {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    if let Some(points) = world.markers().get(marker).points {
        return Some(points);
    }
    kind_has(world, actor, KindFlag::SHARED_POINTS).then(|| world.framework().body.shared_points)
}
