//! The answers of the pair's interrupts: the ways Banjo and Kazooie part, meet and rejoin.

use super::{Answer, AnswerBounds, args};
use crate::actors::player::party::duo::SplitOff;
use crate::actors::player::{DuoState, InterruptId, PartyMode, PlayerSlot};

/// The answers of the pair's codes; `None` for a code that is not this family's.
pub(super) fn answer_pair<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let args = args(world, player);
    match code {
        InterruptId::SPLIT_OFF_CLOCKWORK => {
            world.split_off(player, SplitOff::ClockworkKazooie, &args.position, 0.0);
        }
        InterruptId::SPLIT_OFF_PARTNER => {
            world.split_off(player, SplitOff::Partner, &args.position, 0.0);
        }
        InterruptId::SPLIT_OFF_MUMBO => {
            world.split_off(player, SplitOff::Mumbo, &args.position, 0.0);
        }
        InterruptId::SPLIT_OFF_GOLDEN_GOLIATH => {
            world.split_off(
                player,
                SplitOff::GoldenGoliath,
                &args.position,
                args.values[0],
            );
        }
        InterruptId::REJOIN_AFTER_MUMBO => world.rejoin_after_mumbo(player),
        InterruptId::REJOINED => {
            world.set_party_mode(PartyMode::TOGETHER);
            world.set_duo_state(player, DuoState::TOGETHER);
            let block = world.player_mut(player);
            block.appearance.set_expression(1);
            block.set_transformation(1);
            block.common.set_rejoined(1);
            // Neither accepted nor a state.
            return Some(Answer::IGNORED);
        }
        InterruptId::PAIR_PAD_LEFT | InterruptId::PAIR_PAD_LEFT_AGAIN => {
            let duo = &mut world.player_mut(player).duo;
            duo.set_meeting_requested(0);
            duo.set_apart(0);
        }
        InterruptId::PAIR_PAD_ENTERED => pair_pad_entered(world, player, &args),
        InterruptId::PAIR_PAD_ENTERED_APART => {
            if !world.is_split_up() {
                return Some(Answer::IGNORED);
            }
            let duo = &mut world.player_mut(player).duo;
            duo.set_apart(1);
            duo.set_meeting_point(&args.position);
        }
        InterruptId::REJOIN_OFFERED => world.player_mut(player).duo.set_apart(1),
        InterruptId::REJOIN_WITHDRAWN => world.player_mut(player).duo.set_apart(0),
        _ => return None,
    }
    Some(Answer::ACCEPTED)
}

/// `PAIR_PAD_ENTERED`: when the pair is split up, the one pad was entered by the other; else the
/// meeting point is set to the pad's position, 180 degrees from its first value.
fn pair_pad_entered<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    args: &crate::actors::player::InterruptArgs,
) {
    if world.is_split_up() {
        world.player_mut(player).duo.set_apart(1);
    } else {
        let duo = &mut world.player_mut(player).duo;
        duo.set_meeting_point(&args.position);
        duo.set_meeting_yaw(args.values[0] + 180.0);
        duo.set_meeting_requested(1);
    }
}
