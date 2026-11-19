//! The shadow kind (`overlays/ch/bad/shad.c`): wave 4a, group 1
//! (`presentation.md`). Filled by that unit: the kind lives in the framework,
//! generic over the world, and `bt_game` registers its `info`. Step K0-g1 ports
//! `func_8080082C_chbadshad` ([`remove`]); the rest is later steps'.

use super::array::ActorIndex;
use super::world::ActorWorld;

/// Unlinks the shadow from its owner and marks it for deletion: the owner (the
/// actor of the shadow's link) loses its link, then the shadow is marked
/// ([`Framework::mark_for_deletion`](super::world::Framework::mark_for_deletion)).
///
/// # Panics
///
/// If the link's marker holds an index outside the actor array.
#[doc(alias = "func_8080082C_chbadshad")]
pub fn remove<W: ActorWorld>(world: &mut W, shadow: ActorIndex) {
    let framework = world.framework_mut();
    if let Some(owner_marker) = framework.actors.get(shadow).link {
        let owner = framework.actors.of_marker(&framework.markers, owner_marker);
        framework.actors.get_mut(owner).link = None;
    }
    framework.mark_for_deletion(shadow);
}
