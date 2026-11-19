//! `su/baddie/skeleton.c` (bones and points of an actor's model): wave 4a,
//! group 1 (`presentation.md`). Step K1 ports `subaddieskeleton_entrypoint_4`
//! ([`point_buffer_of`]); the rest of the unit is later steps'.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{KindFlag, kind_has};
use crate::actors::framework::world::ActorWorld;
use bt_render::model::settings::ModelPointsHandle;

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
