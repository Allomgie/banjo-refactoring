//! What is measured once per model and the scaled sizes of an actor's model
//! (`core2/1EDCA30.c`): wave 4a, group 1 (`model_draw.md`, §6:
//! `measure_model`, `prepare_model_override`, the centre, the radii, the
//! bounds).
//!
//! Step K0-g1 ports `func_801040A8` ([`bone_matrices_of`]); the rest is later
//! steps'.

use super::array::ActorIndex;
use super::components::BoneMatricesId;
use super::world::Framework;

/// The block of bone matrices of the actor's marker; `None` without one.
///
/// The original hands out the address of the block (`func_800AE080` of the
/// marker's handle, from the actor's first word); the port hands out the id,
/// and the up-calls take it.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
#[doc(alias = "func_801040A8")]
pub fn bone_matrices_of(framework: &Framework, actor: ActorIndex) -> Option<BoneMatricesId> {
    let marker = framework
        .actors
        .get(actor)
        .marker
        .expect("the actor has a marker");
    framework.markers.get(marker).bone_matrices
}
