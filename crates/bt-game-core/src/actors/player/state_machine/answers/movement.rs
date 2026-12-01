//! The answers of the movement's interrupts: the shoes, the falls and jumps, the control locks.

use super::{Answer, AnswerBounds, args, change_health, flag, set_flag};
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::state_machine::form_data::{
    AnimationTable, falling_state, resting_state, state_animation,
};
use crate::actors::player::state_machine::helpers::fall_state;
use crate::actors::player::{
    InterruptId, MediumClass, PlayerFlagId, PlayerSlot, PlayerStateId, StateClass, StateTraits,
    TransformationId,
};

/// The change of health by the code's lethal literal (0x3E7).
const LETHAL: i32 = 0x3E7;

/// The answers of the shoes (C14); `None` for a code that is not this family's.
pub(super) fn answer_shoes<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let shoes_flag = match code {
        InterruptId::WEAR_SHOES_A => PlayerFlagId::TOUCHING_TURBO_TRAINERS,
        InterruptId::WEAR_SHOES_B => flag::SHOES_B_PENDING,
        InterruptId::WEAR_SHOES_C => flag::SHOES_C_PENDING,
        InterruptId::WEAR_WADING_BOOTS => {
            let time = args(world, player).values[0];
            let block = world.player_mut(player);
            block.flags.set(PlayerFlagId::TOUCHING_WADING_BOOTS);
            block.common.set_boots_time(time);
            return Some(Answer::accepted(fall_state(world, player)));
        }
        _ => return None,
    };
    let time = args(world, player).values[0];
    let talon_trot = {
        let table = &world.players().state_table;
        world
            .player(player)
            .state
            .current_has(table, StateTraits::TALON_TROT)
    };
    let block = world.player_mut(player);
    block.flags.set(shoes_flag);
    block.shoes.set_time(time);
    let next = if talon_trot {
        PlayerStateId::NONE
    } else {
        fall_state(world, player)
    };
    Some(Answer::accepted(next))
}

/// The answers of the movement (C15); `None` for a code that is not this family's.
pub(super) fn answer_movement<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let answer = match code {
        InterruptId::FALL => Answer::accepted(fall_state(world, player)),
        InterruptId::JIGGY_COLLECTED => flag_then_fall(world, player, flag::JIGGY_DANCE_PENDING),
        InterruptId::TIME_UP => flag_then_fall(world, player, flag::TIME_UP_PENDING),
        InterruptId::TIME_UP_KILLED => {
            change_health(world, player, -LETHAL);
            flag_then_fall(world, player, flag::TIME_UP_PENDING)
        }
        InterruptId::TIME_UP_AGAIN => {
            // The state first, then the flag (the other arms set the flag first).
            let next = fall_state(world, player);
            set_flag(world, player, PlayerFlagId::LOSE_BOGGY_RACE);
            Answer::accepted(next)
        }
        InterruptId::PLAIN_JUMP_NEXT => {
            set_flag(world, player, PlayerFlagId::ON_SPRING_PAD);
            Answer::ACCEPTED
        }
        InterruptId::JUMP_KIND_ONE => {
            set_flag(world, player, PlayerFlagId::ON_FLIGHT_PAD);
            Answer::ACCEPTED
        }
        InterruptId::JUMP => Answer::accepted(PlayerStateId::JUMP),
        InterruptId::CLIMB => climb(world, player),
        InterruptId::HALT => halt(world, player),
        InterruptId::STONY_KICKED => Answer::accepted(PlayerStateId::STONY_KICKED),
        InterruptId::SILO_WAIT => Answer::accepted(PlayerStateId::SILO_WAIT),
        InterruptId::RESET_FALL_HEIGHT => {
            world.reset_fall_height(player);
            Answer::IGNORED
        }
        _ => return None,
    };
    Some(answer)
}

/// "The flag is set, then the falling state": the arms of the pick-ups and of the time.
fn flag_then_fall<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    flag: PlayerFlagId,
) -> Answer {
    set_flag(world, player, flag);
    Answer::accepted(fall_state(world, player))
}

/// `CLIMB`: the main player's transformation is asked first; the player starts to climb only
/// without a control lock, when that transformation is the pair or Banjo alone, with the fall
/// not handled yet and not standing.
fn climb<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> Answer {
    let main = world.main_player_transformation();
    let block = world.player(player);
    if block.control_locks.top() == crate::actors::player::ControlLock::NONE
        && (main == TransformationId::BANJO_KAZOOIE || main == TransformationId::BANJO)
        && block.flags.is_clear(PlayerFlagId::FALL_HANDLED)
        && !block.is_stable()
    {
        Answer::accepted(PlayerStateId::CLIMB)
    } else {
        Answer::IGNORED
    }
}

/// `HALT`: always accepted; the state is the flying one when the state's class is flying, else
/// the medium decides (swimming, diving, resting if stable or falling); the target speed and the
/// velocity are cleared.
fn halt<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> Answer {
    let flying = {
        let table = &world.players().state_table;
        world
            .player(player)
            .state
            .current_is(table, StateClass::FLY)
    };
    let next = if flying {
        PlayerStateId::FLY
    } else {
        match LifecycleWorld::medium_class(world, player) {
            MediumClass::AIR => PlayerStateId::SWIM,
            MediumClass::UNDERWATER => PlayerStateId::DIVE_IDLE,
            MediumClass::GROUND => {
                if world.player(player).is_stable() {
                    resting_state(world, player)
                } else {
                    falling_state(world, player)
                }
            }
            _ => PlayerStateId::NONE,
        }
    };
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_speed(0.0);
    physics.set_velocity(None);
    Answer::accepted(next)
}

/// The answers of the control locks (C16); `None` for a code that is not this family's.
pub(super) fn answer_control_lock<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let table = match code {
        InterruptId::CONTROL_LOCKED => AnimationTable::RestLocked,
        InterruptId::CONTROL_WAITING => AnimationTable::RestWaiting,
        InterruptId::CONTROL_LISTENING => AnimationTable::RestListening,
        InterruptId::CONTROL_FACING => {
            return Some(Answer::accepted(rest_state(
                world,
                player,
                AnimationTable::RestListening,
            )));
        }
        _ => return None,
    };
    if world.player(player).may_be_squashed() {
        Some(Answer::accepted(rest_state(world, player, table)))
    } else {
        Some(Answer::IGNORED)
    }
}

/// The state of a table's row for the player's profile.
fn rest_state<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    table: AnimationTable,
) -> PlayerStateId {
    PlayerStateId(i32::from(state_animation(world, player, table).state))
}
