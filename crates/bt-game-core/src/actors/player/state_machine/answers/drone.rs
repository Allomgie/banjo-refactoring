//! The answers of the drone's requests: what the interrupts that start a drone mode ask for.

use super::{
    Answer, AnswerBounds, HitOrigin, args, change_health, marker_of, mount_state, set_hit_origin,
};
use crate::actors::player::state_machine::drone::{DroneRequest, request_drone};
use crate::actors::player::{InterruptId, PlayerSlot};

/// The answers of the drone's codes; `None` for a code that is not this family's.
pub(super) fn answer_drone<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let args = args(world, player);
    let request = match code {
        InterruptId::TRANSFORM => DroneRequest::Transform,
        InterruptId::BUBBLED_AGAIN => DroneRequest::BubbledAgain,
        InterruptId::FALL_TO_DEATH => DroneRequest::FallToDeath,
        InterruptId::SUCKED_UNDER => DroneRequest::SuckedUnder,
        InterruptId::VANISH => DroneRequest::Vanish,
        InterruptId::BUBBLED => DroneRequest::Bubbled { by: args.marker },
        InterruptId::DRAGGED => DroneRequest::Dragged {
            to: &args.position,
            kind: 1,
        },
        InterruptId::DRAGGED_HURT => {
            change_health(world, player, -1);
            DroneRequest::Dragged {
                to: &args.position,
                kind: 1,
            }
        }
        InterruptId::FIRED => {
            set_hit_origin(world, player, HitOrigin::Position);
            DroneRequest::FiredTo(&args.position)
        }
        InterruptId::MOUNT => return Some(Answer::accepted(mount_state(world, player))),
        InterruptId::WALK_TO_ACTOR => {
            world.walk_to_actor(player, &args.position, marker_of(&args));
            return Some(Answer::ACCEPTED);
        }
        _ => return None,
    };
    Some(Answer::accepted(request_drone(world, player, request)))
}
