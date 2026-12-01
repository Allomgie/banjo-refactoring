//! The answers of the view's interrupts: the look requests and the first person's switches.

use super::{Answer, AnswerBounds, args, flag, set_flag};
use crate::actors::player::state_machine::drone::{DroneRequest, request_drone};
use crate::actors::player::{
    FirstPersonMode, InterruptId, PlayerFlagId, PlayerSlot, StateClass, StateTraits,
    TransformationId,
};

/// The answers of the view's codes; `None` for a code that is not this family's.
pub(super) fn answer_view<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let answer = match code {
        InterruptId::LOOK => {
            set_flag(world, player, flag::LOOK_25);
            set_flag(world, player, flag::LOOK_2E);
            set_flag(world, player, flag::LOOK_24);
            Answer::accepted(request_drone(world, player, DroneRequest::Look))
        }
        InterruptId::LOOK_FIXED => {
            set_flag(world, player, flag::LOOK_25);
            set_flag(world, player, flag::LOOK_3A);
            set_flag(world, player, flag::LOOK_24);
            world.player_mut(player).first_person.set_options(6, true);
            Answer::accepted(request_drone(world, player, DroneRequest::Look))
        }
        InterruptId::CODE_69 => {
            set_flag(world, player, flag::LOOK_24);
            let flying = {
                let table = &world.players().state_table;
                world
                    .player(player)
                    .state
                    .current_is(table, StateClass::FLY)
            };
            if flying {
                set_flag(world, player, flag::LOOK_2F);
                set_flag(world, player, flag::LOOK_30);
                world.player_mut(player).first_person.set_options(0xE, true);
                Answer::ACCEPTED
            } else {
                Answer::accepted(request_drone(world, player, DroneRequest::Look))
            }
        }
        InterruptId::FIRST_PERSON_FORBIDDEN => forbid_first_person(world, player),
        InterruptId::FIRST_PERSON_ALLOWED => allow_first_person(world, player),
        InterruptId::CODE_93 => {
            world.first_person_off_if_active(player);
            Answer::ACCEPTED
        }
        InterruptId::CODE_62 => {
            show_in_own_view(world, player, 1, 0);
            Answer::ACCEPTED
        }
        InterruptId::CODE_63 => {
            show_in_own_view(world, player, 0, 1);
            Answer::ACCEPTED
        }
        InterruptId::CODE_5D => {
            if args(world, player).words[0] != 0 {
                set_flag(world, player, PlayerFlagId::BEAK_BOMB_BLOCKED);
            } else {
                world
                    .player_mut(player)
                    .flags
                    .clear(PlayerFlagId::BEAK_BOMB_BLOCKED);
            }
            Answer::ACCEPTED
        }
        _ => return None,
    };
    Some(answer)
}

/// Sets whether the first person was entered by an interrupt and whether the model is shown in the
/// player's own view.
fn show_in_own_view<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    by_interrupt: i32,
    shown: i32,
) {
    let block = world.player_mut(player);
    block.common.set_first_person_by_interrupt(by_interrupt);
    block.model.set_shown_in_own_view(shown);
}

/// `FIRST_PERSON_FORBIDDEN`: the first person is not allowed, the model is shown again if the
/// first person was entered by an interrupt, and the clockwork Kazooie, if there is one while
/// the player is controlled outside the first person's view, is told to stop with the code 0x94.
fn forbid_first_person<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> Answer {
    world.allow_first_person(player, 0);
    if world.player(player).common.first_person_by_interrupt() != 0 {
        world.player_mut(player).model.set_shown_in_own_view(1);
    }
    let in_first_person_class = {
        let table = &world.players().state_table;
        world.player(player).in_first_person_class(table)
    };
    if world.is_controlled(player)
        && world.player(player).common.transformation() != TransformationId::CLOCKWORK_KAZOOIE
        && !in_first_person_class
        && !world.view_is_bound(player)
    {
        let clockwork = world.slot_of_transformation(TransformationId::CLOCKWORK_KAZOOIE);
        if clockwork != PlayerSlot::NONE {
            world.send_interrupt_to(clockwork, InterruptId::CODE_94);
        }
    }
    Answer::ACCEPTED
}

/// `FIRST_PERSON_ALLOWED`: the first person is allowed again, and the model hidden if it was
/// entered by an interrupt; if the player is free to look, the first person goes off when it is
/// active.
fn allow_first_person<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> Answer {
    world.allow_first_person(player, 1);
    if world.player(player).common.first_person_by_interrupt() != 0 {
        world.player_mut(player).model.set_shown_in_own_view(0);
    }
    let free = {
        let table = &world.players().state_table;
        let block = world.player(player);
        !block.is_locked()
            && !block.state.current_has(table, StateTraits::NO_MELT)
            && !block.state.current_has(table, StateTraits::DRONE)
    };
    if free && world.player(player).first_person.mode() == FirstPersonMode::ACTIVE {
        world.first_person_off_if_active(player);
    }
    Answer::ACCEPTED
}
