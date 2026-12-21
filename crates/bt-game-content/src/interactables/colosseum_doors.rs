//! The three doors of the kickball colosseum in Hailfire Peaks (`overlays/ch/colldoors.c`,
//! overlay `chcolldoors`): when a door's round is won it waits one and a half seconds, unlocks the
//! round's replay entry and rises by 250 units; a door whose round was won earlier is open from
//! the start.
//!
//! The copy of the stadium's doors ([`kickball_stadium_doors`](super::kickball_stadium_doors))
//! that rises; it shares [`RoundDoor`], the states and the services with it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chcolldoors_entrypoint_0` | [`colosseum_door_info`] |
//! | `func_80800000_chcolldoors` | [`colosseum_door_first_update`] |
//! | `func_808000B8_chcolldoors` | [`colosseum_door_update`] |
//!
//! - **\[D\] The first update's variant.** Three variants are placed; for another the original
//!   tests an undefined word. The port panics with a message of its own (`DEVIATIONS.md`).
//! - **\[D\] The state number is stored directly**, as in the stadium's doors.

use super::kickball_stadium_doors::{
    ROUND_DOOR_OPEN, ROUND_DOOR_OPENING, ROUND_DOOR_SHUT, RoundDoor, RoundDoorsServices,
};
use crate::interactables::door::DoorKindsWorld;
use crate::interactables::kind_data;
use crate::kind::{KindState, local, local_mut};
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, SpawnHook};
use bt_game_core::actors::framework::kit::audio::update_loop_sound;
use bt_game_core::actors::framework::model_draw::set_standard_draw;
use bt_game_core::actors::framework::spawn::construct_from_argument;
use bt_game_core::actors::framework::{ActorIndex, ActorInfo, KindEntry};
use bt_game_core::subsystems::paths::follower::follow_path;
use bt_game_core::subsystems::progress::GameFlag;

/// The actor id of the colosseum's doors.
pub const COLOSSEUM_DOOR: ActorId = ActorId(0x1A4);

/// The colosseum door's local state: the height at which the door stops rising (word 1 of the
/// actor's data).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColosseumDoor {
    /// The height the door rises to.
    pub open_height: f32,
}

impl KindState for ColosseumDoor {}

/// The round of a colosseum door's variant; `None` for another variant.
pub fn colosseum_round(variant: u32) -> Option<RoundDoor> {
    let (won, replay_entry) = match variant {
        0x33 => (0x577, 0x6E),
        0x34 => (0x368, 0x6F),
        0x35 => (0x369, 0x70),
        _ => return None,
    };
    Some(RoundDoor {
        won: GameFlag(won),
        replay_entry,
    })
}

/// How far the door rises.
const RISE: f32 = 250.0;
/// How fast it rises, per second.
const RISE_SPEED: f32 = 150.0;
/// The seconds a won round's door waits before it rises.
const RISE_DELAY: f32 = 1.5;

/// The kind's entry for the registry.
pub fn colosseum_door_entry<W: RoundDoorsServices + DoorKindsWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(468, 0x8080_0280),
        info: colosseum_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chcolldoors_entrypoint_0")]
pub fn colosseum_door_info<W: RoundDoorsServices + DoorKindsWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(colosseum_door_update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        first_update: Some(colosseum_door_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        ..ActorInfo::default()
    }
}

/// A door whose round is won is open from the start, risen.
///
/// # Panics
///
/// For a variant the original does not place.
#[doc(alias = "func_80800000_chcolldoors")]
pub fn colosseum_door_first_update<W: RoundDoorsServices>(world: &mut W, actor: ActorIndex) {
    let variant = world.actors().get(actor).behaviour.placement_value();
    let round = colosseum_round(variant)
        .unwrap_or_else(|| panic!("the colosseum door's variant {variant:#x} is not one placed"));
    if world.progress_flag(round.won) {
        let this = world.actors_mut().get_mut(actor);
        this.territory.set_kind_state(ROUND_DOOR_OPEN);
        this.position.y += RISE;
    }
}

/// A shut door asks for its round every frame, unlocks its replay entry, keeps its delay and
/// when the round is won starts to rise; a rising door waits out its delay, then rises at its
/// speed to the open height, with its loop sound.
#[doc(alias = "func_808000B8_chcolldoors")]
pub fn colosseum_door_update<W: RoundDoorsServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (state, variant) = (
        this.territory.kind_state(),
        this.behaviour.placement_value(),
    );
    match state {
        ROUND_DOOR_SHUT => {
            let mut won = false;
            if let Some(round) = colosseum_round(variant) {
                won = world.progress_flag(round.won);
                world.actors_mut().get_mut(actor).timer = RISE_DELAY;
                world.unlock_frontend_entry(round.replay_entry);
            }
            if won {
                let this = world.actors_mut().get_mut(actor);
                this.territory.set_kind_state(ROUND_DOOR_OPENING);
                let height = this.position.y + RISE;
                local_mut::<W, ColosseumDoor>(world, actor).open_height = height;
            }
        }
        ROUND_DOOR_OPENING => {
            let delta = world.frame_time().delta();
            if world.actors().get(actor).timer <= 0.0 {
                let position = world.actors().get(actor).position;
                let sound = world.content().interactables.kickball_doors.colosseum_loop;
                update_loop_sound(world, actor, &position, true, sound);
                let open_height = local::<W, ColosseumDoor>(world, actor).open_height;
                let this = world.actors_mut().get_mut(actor);
                if this.position.y < open_height {
                    this.position.y += RISE_SPEED * delta;
                } else {
                    this.territory.set_kind_state(ROUND_DOOR_OPEN);
                }
            } else {
                world.actors_mut().get_mut(actor).timer -= delta;
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rounds_are_the_three_placed_variants() {
        let flags: Vec<_> = (0x33..=0x35)
            .map(|variant| colosseum_round(variant).expect("a placed variant"))
            .map(|round| (round.won.0, round.replay_entry))
            .collect();
        assert_eq!(flags, [(0x577, 0x6E), (0x368, 0x6F), (0x369, 0x70)]);
        assert_eq!(colosseum_round(0x32), None);
        assert_eq!(colosseum_round(0x36), None);
    }
}
