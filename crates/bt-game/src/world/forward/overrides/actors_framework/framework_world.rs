use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::messages::{Message, ReplyRef, send_message};
use bt_game_core::actors::framework::world::ActorWorld;

use crate::world::World;

/// `func_8010108C` with message 0xA2, then `func_80101080`: as many points as the reply counts, from
/// the list the pointer register names. The lists are the content's, so each kind that answers the
/// message has its arm here.
///
/// # Panics
///
/// If the reply counts points of a kind whose list is not resolved here yet.
pub(in crate::world) fn target_points(world: &mut World, actor: ActorIndex) -> Vec<Vec3> {
    let count = send_message(world, actor, Message::TARGET_POINTS, 0);
    let Ok(count @ 1..) = usize::try_from(count) else {
        return Vec::new();
    };
    let bosses = &world.content.bosses;
    let points: &[Vec3] = match world.replies().pointer() {
        Some(ReplyRef::MrPatchTargets) => &bosses.mr_patch.target_points,
        Some(ReplyRef::WooFakFakTarget) => {
            std::slice::from_ref(&bosses.lord_woo_fak_fak.target_point)
        }
        // Grunty answers the message too: the arm comes with the kind.
        Some(ReplyRef::Marker(_) | ReplyRef::AnimationTable(_) | ReplyRef::IceChunks(_)) | None => {
            not_ported!("the target points of another kind", "framework_world")
        }
    };
    points[..count].to_vec()
}
