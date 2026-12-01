//! The answers of the hits: bites, knocks, hits, deaths and squashes, with the helpers they share.

use super::{
    Answer, AnswerBounds, HitOrigin, args, change_health, guarded, health, hit_from_ahead,
    hurt_or_death_state, ignores_hits, marker_of, set_hit_origin, slot_word, squashed_state,
};
use crate::actors::player::state_machine::drone::{DroneRequest, request_drone};
use crate::actors::player::state_machine::form_data::{hurt_state, knocked_state};
use crate::actors::player::{InterruptId, PlayerSlot, PlayerStateId, StateClass, TransformationId};

/// The actor a shot player's death is told to in a deathmatch (the code's literal).
const DEATHMATCH_LISTENER: i32 = 708;

/// The change of health by the code's lethal literal (0x3E7).
const LETHAL: i32 = 0x3E7;

/// "Take the hit, then hurt": the hit's origin, one point of health, the hurt state.
fn take_hit<W: AnswerBounds>(world: &mut W, player: PlayerSlot, origin: HitOrigin) -> Answer {
    set_hit_origin(world, player, origin);
    change_health(world, player, -1);
    Answer::accepted(hurt_or_death_state(world, player, false))
}

/// The answers of the bites (C8); `None` for a code that is not this family's.
pub(super) fn answer_bite<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let answer = match code {
        InterruptId::BITTEN_UNLESS_SHRUGGED => {
            if ignores_hits(world, player) {
                Answer::IGNORED
            } else {
                world.player_mut(player).interrupt.set_word(0, 1);
                bitten(world, player, 1)
            }
        }
        InterruptId::BITTEN => bitten(world, player, 0),
        InterruptId::SWALLOWED => bitten(world, player, 2),
        _ => return None,
    };
    Some(answer)
}

/// The body of `BITTEN` and `SWALLOWED` (`kind` 0: bitten, 2: swallowed; 1 as `BITTEN` after the
/// shrug's test): health by the first word unless it is 0, then death or the drone's request.
fn bitten<W: AnswerBounds>(world: &mut W, player: PlayerSlot, kind: u8) -> Answer {
    let args = args(world, player);
    let damage = args.words[0];
    if damage != 0 {
        change_health(world, player, damage.wrapping_neg());
    }
    let next = if health(world, player) == 0 {
        hurt_or_death_state(world, player, true)
    } else if kind == 2 {
        request_drone(
            world,
            player,
            DroneRequest::Dragged {
                to: &args.position,
                kind: 2,
            },
        )
    } else {
        request_drone(world, player, DroneRequest::Bitten)
    };
    Answer::accepted(next)
}

/// The answers of the knocks (C9); `None` for a code that is not this family's.
pub(super) fn answer_knock<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let answer = match code {
        InterruptId::PUSHED_FROM_MARKER | InterruptId::PUSHED_FROM_POINT => {
            if ignores_hits(world, player) {
                Answer::IGNORED
            } else {
                let origin = if code == InterruptId::PUSHED_FROM_MARKER {
                    HitOrigin::Marker
                } else {
                    HitOrigin::Position
                };
                set_hit_origin(world, player, origin);
                Answer::accepted(knocked_state(world, player))
            }
        }
        InterruptId::THROWN | InterruptId::THROWN_HARD => {
            set_hit_origin(world, player, HitOrigin::Position);
            let diving = {
                let table = &world.players().state_table;
                let block = world.player(player);
                block.in_water() != 0 && block.state.current_is(table, StateClass::DIVE)
            };
            Answer::accepted(if diving {
                PlayerStateId::DIVE_BOUNCE
            } else {
                knocked_state(world, player)
            })
        }
        InterruptId::KNOCKBACK_ATTACKER => {
            let marker = args(world, player).marker;
            world.player_mut(player).knockback.set_attacker(marker);
            Answer::ACCEPTED
        }
        _ => return None,
    };
    Some(answer)
}

/// The answers of the hits (C10); `None` for a code that is not this family's.
pub(super) fn answer_hit<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let answer = match code {
        InterruptId::KILLED_FROM_AHEAD => {
            change_health(world, player, -LETHAL);
            hit_ahead(world, player)
        }
        InterruptId::HIT_FROM_AHEAD => hit_ahead(world, player),
        InterruptId::HIT_BY_EGG => hit_by_egg(world, player),
        InterruptId::HIT => {
            if guarded(world, player) && world.marker_collidable(player) {
                take_hit(world, player, HitOrigin::AheadOfMainPlayer)
            } else {
                Answer::IGNORED
            }
        }
        InterruptId::HIT_UNGUARDED => take_hit(world, player, HitOrigin::AheadOfMainPlayer),
        InterruptId::HIT_FROM_MARKER => {
            if guarded(world, player) {
                hit_from_marker(world, player)
            } else {
                Answer::IGNORED
            }
        }
        InterruptId::HIT_FROM_MARKER_UNGUARDED => hit_from_marker(world, player),
        InterruptId::HIT_FROM_POINT => {
            if world.player(player).invulnerability.state() != 3 {
                take_hit(world, player, HitOrigin::Position)
            } else {
                Answer::IGNORED
            }
        }
        InterruptId::HIT_FROM_POINT_UNGUARDED => take_hit(world, player, HitOrigin::Position),
        InterruptId::SHOT => shot(world, player),
        _ => return None,
    };
    Some(answer)
}

/// `HIT_FROM_AHEAD` (and the end of `KILLED_FROM_AHEAD`): the hit from ahead of the player, hurt.
fn hit_ahead<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> Answer {
    hit_from_ahead(world, player);
    Answer::accepted(hurt_or_death_state(world, player, false))
}

/// `HIT_BY_EGG`: the egg's impact gives the kind of hit, which is kept in the interrupt's first
/// word (two above the egg's own number); then, if the player is guarded, the egg's marker is the
/// origin and the health drops unless the egg's actor answers its message with 1.
fn hit_by_egg<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> Answer {
    let marker = marker_of(&args(world, player));
    let kind = world.egg_kind_of(marker);
    let hit_kind = i32::from(world.egg_hit_kind(kind)) + 2;
    world.player_mut(player).interrupt.set_word(0, hit_kind);
    if !guarded(world, player) {
        return Answer::IGNORED;
    }
    set_hit_origin(world, player, HitOrigin::Marker);
    if world.send_egg_hit(marker, slot_word(player)) != 1 {
        change_health(world, player, -1);
    }
    Answer::accepted(hurt_or_death_state(world, player, false))
}

/// `HIT_FROM_MARKER`'s body (and `HIT_FROM_MARKER_UNGUARDED`): the marker is the origin, and the
/// health drops unless the marker's actor answers the egg's message with 1.
fn hit_from_marker<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> Answer {
    set_hit_origin(world, player, HitOrigin::Marker);
    let marker = marker_of(&args(world, player));
    if world.send_egg_hit(marker, slot_word(player)) != 1 {
        change_health(world, player, -1);
    }
    Answer::accepted(hurt_or_death_state(world, player, false))
}

/// `SHOT`: unless the player is invulnerable, the shot's point is the origin and the health drops
/// by the first word; in a deathmatch the shooter is told if no health is left, and a bee is hurt
/// even then.
fn shot<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> Answer {
    if world.player(player).invulnerability.state() == 3 {
        return Answer::IGNORED;
    }
    set_hit_origin(world, player, HitOrigin::Position);
    let args = args(world, player);
    change_health(world, player, args.words[0].wrapping_neg());
    let next = if world.player(player).deathmatch.is_some() {
        if health(world, player) == 0 {
            let word = slot_word(player).wrapping_mul(16) | args.words[2];
            world.send_shot_dead(DEATHMATCH_LISTENER, word);
        }
        if world.player(player).common.transformation() == TransformationId::BEE {
            hurt_state(world, player)
        } else {
            hurt_or_death_state(world, player, false)
        }
    } else {
        hurt_or_death_state(world, player, false)
    };
    Answer::accepted(next)
}

/// The answers of the deaths (C11); `None` for a code that is not this family's.
pub(super) fn answer_death<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let answer = match code {
        InterruptId::CHOKE => {
            let pair_or_banjo = world.transformation_mask(player).0 & 0x201 != 0;
            Answer::accepted(if pair_or_banjo {
                PlayerStateId::CHOKE_DIE
            } else {
                hurt_or_death_state(world, player, true)
            })
        }
        InterruptId::CRASH_OUT => Answer::accepted(PlayerStateId::CRASH_OUT),
        InterruptId::KILLED => {
            change_health(world, player, -LETHAL);
            world.announce_death(player);
            world.trigger_death(player);
            Answer::ACCEPTED
        }
        InterruptId::DROWN => Answer::accepted(PlayerStateId::DROWN),
        _ => return None,
    };
    Some(answer)
}

/// The answers of the squashes (C12); `None` for a code that is not this family's. The four that
/// give a state leave the reply `IGNORED`.
pub(super) fn answer_squash<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    code: InterruptId,
) -> Option<Answer> {
    let (kind, to_last_health) = match code {
        InterruptId::SQUASHED => (1, false),
        InterruptId::SQUASHED_TO_LAST_HEALTH => (1, true),
        InterruptId::SQUASHED_SIDEWAYS => (2, false),
        InterruptId::SQUASHED_SIDEWAYS_TO_LAST_HEALTH => (2, true),
        InterruptId::SQUASH_ONLY => {
            world.squash(player, 1);
            return Some(Answer::IGNORED);
        }
        _ => return None,
    };
    world.squash(player, kind);
    Some(Answer::ignored_with(squashed_state(
        world,
        player,
        to_last_health,
    )))
}
