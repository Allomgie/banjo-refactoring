//! The three doors of the kickball stadium in Mayahem Temple (`overlays/ch/stadiumdoors.c`,
//! overlay `chstadiumdoors`): each opens once its round is won and unlocks the round's replay
//! entry in the frontend.
//!
//! The doors of Hailfire Peaks' colosseum ([`colosseum_doors`](super::colosseum_doors)) are their
//! copy that rises instead of turning; the two share [`RoundDoor`], the three states
//! ([`ROUND_DOOR_SHUT`], [`ROUND_DOOR_OPENING`], [`ROUND_DOOR_OPEN`]) and [`RoundDoorsServices`].
//!
//! | Original | Rust |
//! |---|---|
//! | `chstadiumdoors_entrypoint_0` | [`stadium_door_info`] |
//! | `func_80800000_chstadiumdoors` | [`stadium_door_first_update`] |
//! | `func_808000FC_chstadiumdoors` | [`stadium_door_update`] |
//!
//! - **\[D\] The state number is stored directly** (a bit-field store in the original), not through
//!   `start_animation`: the doors have no animation to start.

use crate::interactables::door::{DoorKindsWorld, DoorWorld};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, SpawnHook};
use bt_game_core::actors::framework::kit::audio::{SoundDesc, update_loop_sound};
use bt_game_core::actors::framework::model_draw::set_standard_draw;
use bt_game_core::actors::framework::spawn::construct_from_argument;
use bt_game_core::actors::framework::{ActorIndex, ActorInfo, KindEntry};
use bt_game_core::subsystems::paths::follower::follow_path;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::ManagerWorld;

/// The actor id of the stadium's doors.
pub const STADIUM_DOOR: ActorId = ActorId(0x172);

/// The door is shut and waits for its round to be won (state 1).
pub const ROUND_DOOR_SHUT: u32 = 1;
/// The door opens: it turns, or rises, after a delay (state 2).
pub const ROUND_DOOR_OPENING: u32 = 2;
/// The door is open (state 3).
pub const ROUND_DOOR_OPEN: u32 = 3;

/// What the round doors reach of the game: the door library's bundle (the actors, the flags, the
/// sounds, the time), what the standard hooks of their descriptors reach, and the frontend.
pub trait RoundDoorsServices: DoorWorld + ManagerWorld {
    /// Unlocks an entry of the frontend's list of replays (`_gcfrontend_entrypoint_9`;
    /// `SessionWorld::unlock_frontend_entry`).
    fn unlock_frontend_entry(&mut self, entry: i32);
}

/// The round a door belongs to: the flag that says it is won and the frontend entry it unlocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoundDoor {
    /// The flag of the won round.
    pub won: GameFlag,
    /// The frontend entry.
    pub replay_entry: i32,
}

/// The placement value of the first door of the kickball lobbies.
pub const FIRST_ROUND_VARIANT: u32 = 0x33;

/// The round of a stadium door's variant; `None` for another variant.
pub fn stadium_round(variant: u32) -> Option<RoundDoor> {
    let (won, replay_entry) = match variant {
        0x33 => (0x576, 0x60),
        0x34 => (0x5E, 0x61),
        0x35 => (0x5F, 0x62),
        _ => return None,
    };
    Some(RoundDoor {
        won: GameFlag(won),
        replay_entry,
    })
}

/// The yaw an open door has (and turns to).
const OPEN_YAW: f32 = -85.0;
/// The step the door turns by in a frame, and how near its yaw must be to the open one.
const TURN_STEP: f32 = 1.0;
/// The packed sound of a door that has arrived and the packed distances it is heard from.
const ARRIVAL_SOUND: i32 = 0x6651_94CC;
const ARRIVAL_DISTANCES: i32 = 0x1388_09C4;

/// The doors' ROM content (shared with the colosseum's doors).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KickballDoorsData {
    /// `D_80800270_chstadiumdoors`: the loop sound of the stadium's doors.
    pub stadium_loop: SoundDesc,
    /// `D_80800270_chcolldoors`: the loop sound of the colosseum's doors.
    pub colosseum_loop: SoundDesc,
}

/// The kind's entry for the registry.
pub fn stadium_door_entry<W: RoundDoorsServices + DoorKindsWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(420, 0x8080_0280),
        info: stadium_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chstadiumdoors_entrypoint_0")]
pub fn stadium_door_info<W: RoundDoorsServices + DoorKindsWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(stadium_door_update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        first_update: Some(stadium_door_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        ..ActorInfo::default()
    }
}

/// A door whose round is won is open from the start, turned, and its replay entry is unlocked.
#[doc(alias = "func_80800000_chstadiumdoors")]
pub fn stadium_door_first_update<W: RoundDoorsServices>(world: &mut W, actor: ActorIndex) {
    let variant = world.actors().get(actor).behaviour.placement_value();
    let Some(round) = stadium_round(variant) else {
        return;
    };
    if world.progress_flag(round.won) {
        let this = world.actors_mut().get_mut(actor);
        this.territory.set_kind_state(ROUND_DOOR_OPEN);
        this.rotation.y = OPEN_YAW;
        world.unlock_frontend_entry(round.replay_entry);
    }
}

/// A shut door starts to turn when its round is won; a turning door keeps its loop sound, turns
/// towards the open yaw and, when it has arrived, plays its sound and stays open.
#[doc(alias = "func_808000FC_chstadiumdoors")]
pub fn stadium_door_update<W: RoundDoorsServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (state, variant) = (
        this.territory.kind_state(),
        this.behaviour.placement_value(),
    );
    match state {
        ROUND_DOOR_SHUT => {
            let Some(round) = stadium_round(variant) else {
                return;
            };
            if world.progress_flag(round.won) {
                let this = world.actors_mut().get_mut(actor);
                this.territory.set_kind_state(ROUND_DOOR_OPENING);
                this.target_yaw = OPEN_YAW;
            }
        }
        ROUND_DOOR_OPENING => {
            let position = world.actors().get(actor).position;
            let sound = world.content().interactables.kickball_doors.stadium_loop;
            update_loop_sound(world, actor, &position, true, sound);
            let this = world.actors_mut().get_mut(actor);
            if !this.facing_target(TURN_STEP) {
                this.turn_yaw_by(TURN_STEP);
                return;
            }
            world.play_packed_positional_sound(ARRIVAL_SOUND, &position, ARRIVAL_DISTANCES);
            world
                .actors_mut()
                .get_mut(actor)
                .territory
                .set_kind_state(ROUND_DOOR_OPEN);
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
            .map(|variant| stadium_round(variant).expect("a placed variant"))
            .map(|round| (round.won.0, round.replay_entry))
            .collect();
        assert_eq!(flags, [(0x576, 0x60), (0x5E, 0x61), (0x5F, 0x62)]);
        assert_eq!(stadium_round(0x32), None);
        assert_eq!(stadium_round(0x36), None);
    }
}
