//! The answers of the items' interrupts and of the return point.

use super::{Answer, AnswerBounds, AnswerWorld, args};
use crate::actors::player::abilities::deathmatch_ammo::DeathmatchAmmo;
use crate::actors::player::{InterruptId, PlayerSlot};
use crate::world::manager::MapId;
use crate::world::transit::ReturnPoint;

/// The answers of the items (C17); `None` for a code that is not this family's.
pub(super) fn answer_item<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let args = args(world, player);
    match code {
        InterruptId::COUGH_OFF => world.player_mut(player).set_cough(1),
        InterruptId::COUGH_ON => world.player_mut(player).set_cough(2),
        InterruptId::CLOCKWORK_RELEASED => world.unlock_clockwork_input(player),
        InterruptId::UNLIMITED_EGGS => world.set_unlimited_eggs(player, args.values[0]),
        // The word goes on as it is; the original's call takes its low byte.
        InterruptId::SELECT_EGG => world.select_egg(player, args.words[0]),
        InterruptId::TURN_INVISIBLE => world.make_invisible(player, args.values[0]),
        InterruptId::GIVE_ITEM => {
            if world.player(player).deathmatch.is_some() {
                let egg = DeathmatchAmmo::egg_of_item(args.words[0]);
                world.change_ammo(player, egg, args.words[1]);
            } else {
                world.add_to_counter(args.words[0], args.words[1]);
            }
        }
        InterruptId::HURT_SOUND => {
            return Some(if AnswerWorld::hurt_sound(world, player, args.words[0]) {
                Answer::ACCEPTED
            } else {
                Answer::IGNORED
            });
        }
        _ => return None,
    }
    Some(Answer::ACCEPTED)
}

/// The answers of the return point (C18); `None` for a code that is not this family's.
pub(super) fn answer_return_point<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    match code {
        InterruptId::SET_RETURN_POINT => {
            let args = args(world, player);
            // The two words are taken as halfwords.
            let new = ReturnPoint {
                map: MapId(args.words[0] as u16),
                entrance: args.words[1] as i16,
            };
            if world.return_point().is_none_or(|old| old != new) {
                world.push_return_point(new);
            }
        }
        InterruptId::DROP_RETURN_POINT => world.pop_return_point(),
        InterruptId::RETURN_TO_MAP => world.return_to_map(player),
        _ => return None,
    }
    Some(Answer::ACCEPTED)
}
