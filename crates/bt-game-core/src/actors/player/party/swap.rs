//! The party's mode and the swap between its members.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/party_members.md` fills it in
//! its own step. Wave 4c's step K0-E ports three of its world functions, which K0-a deferred for
//! want of a constructible roster: [`set_party_mode`] (`func_800F911C`), [`reveal_screen`]
//! (`func_800F9400`) and [`cover_screen`] (`func_800F9444`). Wave 4c's step K1a ports the two
//! readers of the main player that return their out-parameters, [`main_and_other`]
//! (`func_800F9354`) and [`main_and_transformation`] (`func_800F93C4`).
//!
//! Wave 4c's step K1b ports [`main_pair`] (`func_800F92CC`), [`enter_swap_state`]
//! (`func_800F9488`), [`start_swap`] (`func_800F9A6C`), [`poll_swap`] (`func_800F9C6C`) and
//! [`update_party`] (`func_800F9198`).
//!
//! The rest of the plan's functions (wave 4c, rest of `g1/party_members`) are the swap's entries:
//! [`Party::reset_swap`] (`func_800F9A24`), [`Party::restart_swap`] (`func_800F9A44`),
//! [`hand_back`] (`func_800F9AAC`), [`Party::end_clockwork_kazooie`] (`func_800F9ADC`),
//! [`return_from_clockwork_kazooie`] (`func_800F9AFC`), [`hand_back_from_clockwork_kazooie`]
//! (`func_800F9B54`), [`leave_clockwork_kazooie_cutscene`] (`func_800F9BA4`), [`request_regroup`]
//! (`func_800F9BC4`) and [`Party::request_rejoin`] (`func_800F9C38`).
//!
//! Equivalence decisions of the rest:
//! - The states 0, 1, 12, 18 and 19 have neither exit nor entry actions in `func_800F9488`, and
//!   the old state's exit actions only run when the new state is 1 after another one: the entries
//!   that go to them only store the state (`Party` methods, no world). `func_800F9AAC` goes to
//!   state 11, whose entry is the hand-back ([`hand_back`] stores the two slots and runs it).
//! - `func_800F9AFC` also asks the main player's slot and transformation
//!   (`func_800F93C4`) and uses neither: the port leaves the call out.
//! - `func_800F9B54` removes the clockwork Kazooie through `func_800F82C0`, which only marks the
//!   slot as leaving (`Players::mark_leaving`); the hand-back state's entry (`func_800F9488`, 11)
//!   asks the world to remove the player (`func_800F759C`). The slot -1 (no clockwork Kazooie)
//!   panics with a message of its own (glitch candidate).
//! - `func_800BEAF4` (the map's sections refresh) is declared by the narrow trait
//!   [`RegroupWorld`]; its owner is `world::scene`.
//!
//! Equivalence decisions of step K1b:
//! - `func_800F9488` is one function with a `switch` on the old state for the exit actions and
//!   one on the new state for the entry actions, as the plan's cut (§6) says: the old state's
//!   exit actions, the store, then one handler per family. The two states that give control back
//!   share `give_control`.
//! - The states 2, 3, 5 and 16 to 17 read the main player's pair; a main player that is neither
//!   Banjo nor Kazooie leaves the other's id unwritten in the original (a local never written,
//!   category D): the port panics with "the main player is neither Banjo nor Kazooie" (glitch
//!   candidate, plan C19). States 4 and 6 do not use the other's id, and do not stop.
//! - The hand-back slots (`D_80135521`, `D_80135522`) are read as bytes, zero-extended (`lbu`).
//! - The world functions that spawn and remove players, make a player the main one, change a
//!   transformation, force a state or send an interrupt are the world's services (`PartyWorld`,
//!   `PlayerWorld`, `StateMachineWorld`).
//!
//! Equivalence decisions:
//! - `func_800F9400` and `func_800F9444` are declared `int` and return nothing (category D; no
//!   caller reads the word): they return `()`.
//! - The two screen functions and the two readers of the main player are `pub` here although the
//!   plan keeps them private: their callers (the swap's state entry `func_800F9488` and the
//!   swap's other functions) are later steps'.
//! - The out-parameters of `func_800F9354` and `func_800F93C4` are returned (O6). Where the main
//!   player is neither Banjo (0xA) nor Kazooie (0xB), `func_800F9354` leaves its third
//!   out-parameter as the caller had it (a local never written, category D): the port returns
//!   `None` there and the callers decide (plan C19).

use crate::actors::framework::world::ScreenEffectWorld;
use crate::actors::player::ControlLock;
use crate::actors::player::InterruptId;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::party::Party;
use crate::actors::player::party::PartyByte;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::party::SwapState;
use crate::actors::player::party::parked::{
    MemberCameraWorld, park_member, place_beside, unpark_player,
};
use crate::actors::player::state_machine::StateMachineWorld;
use crate::actors::player::vitals::VitalsWorld;
use crate::subsystems::cutscene::CutsceneWorld;
use crate::subsystems::ui::UiWorld;
use crate::world::manager::ManagerWorld;
use crate::world::transit::TransitWorld;
use bt_core::math::vec3;

/// The transition-list entry of the swap's "reveal" for Banjo and Banjo-Kazooie.
const REVEAL_BANJO: i32 = 0xC;
/// The entry of the swap's "cover" for Banjo and Banjo-Kazooie.
const COVER_BANJO: i32 = 0xD;
/// The entry of the swap's "reveal" for every other transformation.
const REVEAL_OTHER: i32 = 0xE;
/// The entry of the swap's "cover" for every other transformation.
const COVER_OTHER: i32 = 0xF;

/// Sets the party's mode, as it comes (any byte \[O1\]). The air's timer pauses while the mode is
/// [`PartyMode::SWAPPING`]: it is paused after the store when the new mode is, and resumed before
/// it when the old mode was.
#[doc(alias = "func_800F911C")]
pub fn set_party_mode<W: PlayersState + VitalsWorld>(world: &mut W, mode: PartyMode) {
    if world.players().party.mode == PartyMode::SWAPPING {
        world.pause_air(0);
    }
    world.players_mut().party.mode = mode;
    if mode == PartyMode::SWAPPING {
        world.pause_air(1);
    }
}

/// Whether the swap's screen effects for a member are Banjo's (Banjo-Kazooie's, Banjo's) or
/// another's.
fn is_banjo_side(who: TransformationId) -> bool {
    who == TransformationId::BANJO || who == TransformationId::BANJO_KAZOOIE
}

/// Starts the transition that uncovers the screen for a member.
#[doc(alias = "func_800F9400")]
pub fn reveal_screen<W: ScreenEffectWorld>(world: &mut W, who: TransformationId) {
    let entry = if is_banjo_side(who) {
        REVEAL_BANJO
    } else {
        REVEAL_OTHER
    };
    world.start_listed_transition(entry);
}

/// Starts the transition that covers the screen for a member.
#[doc(alias = "func_800F9444")]
pub fn cover_screen<W: ScreenEffectWorld>(world: &mut W, who: TransformationId) {
    let entry = if is_banjo_side(who) {
        COVER_BANJO
    } else {
        COVER_OTHER
    };
    world.start_listed_transition(entry);
}

/// The main player's slot and transformation, and the other member of the pair: Kazooie (0xB)
/// for Banjo (0xA) and the reverse; `None` for any other transformation, where the original
/// leaves its out-parameter unwritten.
#[doc(alias = "func_800F9354")]
pub fn main_and_other<W: PlayersState>(
    world: &W,
) -> (PlayerSlot, TransformationId, Option<TransformationId>) {
    let (main, id) = main_and_transformation(world);
    let other = match id {
        TransformationId::BANJO => Some(TransformationId::KAZOOIE),
        TransformationId::KAZOOIE => Some(TransformationId::BANJO),
        _ => None,
    };
    (main, id, other)
}

/// The main player's slot and its transformation.
///
/// # Panics
///
/// If the main player's slot holds no player ([`PlayersState::player`]).
#[doc(alias = "func_800F93C4")]
pub fn main_and_transformation<W: PlayersState>(world: &W) -> (PlayerSlot, TransformationId) {
    let main = world.players().main();
    (main, world.player(main).common.transformation())
}

/// The main player's slot and transformation, the other member of the pair's transformation, and
/// the slot that member plays in (`func_800F92CC`; the out-parameters are returned).
///
/// # Panics
///
/// "main_pair: the main player is neither Banjo nor Kazooie" where the original leaves the other's
/// id as the caller had it and asks the roster for the slot of that stale value (glitch
/// candidate, plan C19).
#[doc(alias = "func_800F92CC")]
pub fn main_pair<W: PlayersState>(
    world: &W,
) -> (PlayerSlot, TransformationId, TransformationId, PlayerSlot) {
    let (main, id, other) = main_and_other(world);
    let other = other.expect("main_pair: the main player is neither Banjo nor Kazooie");
    (main, id, other, world.players().slot_of(other))
}

/// The state's interrupt that puts a player at a point (`func_800F7CF4`'s 0x50).
const PUT_AT_POINT: InterruptId = InterruptId(0x50);
/// The interrupt that tells a player it is back with the other (`func_800F7B9C`'s 0x60).
const BACK_TOGETHER: InterruptId = InterruptId(0x60);
/// The distance squared under which Kazooie is left where she is (220 squared).
const NEAR: f32 = 48400.0;

/// Gives control to a player: it is the main player, its parked member goes, and it pushes and is
/// pushed again.
fn give_control<W: PlayersState + PartyWorld>(world: &mut W, player: PlayerSlot) {
    world.set_main_player(player);
    unpark_player(world, player);
    world.player_mut(player).common.set_push_switches(1, 1);
}

/// The exit actions of the old state: the screens that were uncovered hand control back when the
/// swap is over.
fn leave_swap_state<W: PlayersState>(world: &mut W, old: SwapState) {
    match old {
        SwapState::RevealHere => {
            let (character, ..) = main_pair(world);
            let player = world.player_mut(character);
            player.set_control_lock(ControlLock::NONE);
            player.common.set_push_switches(1, 1);
        }
        SwapState::RevealAway => {
            let (character, ..) = main_and_other(world);
            unpark_player(world, character);
            let player = world.player_mut(character);
            player.common.set_push_switches(1, 1);
            player.set_control_lock(ControlLock::NONE);
        }
        SwapState::RevealFollower => {
            let (character, _) = main_and_transformation(world);
            unpark_player(world, character);
            let player = world.player_mut(character);
            player.common.set_push_switches(1, 1);
            player.set_control_lock(ControlLock::NONE);
        }
        SwapState::RevealRegroup => {
            world.players_mut().party.unpark(TransformationId::BANJO);
        }
        _ => {}
    }
}

/// Enters the swap state `state` (`func_800F9488`): the old state's exit actions run first, when
/// the new state is idle; then the state is stored and its entry actions run. Reset (0), idle
/// (1), the end of the clockwork Kazooie (12) and the two requests (18, 19) have none.
///
/// # Panics
///
/// As [`main_pair`] for the states that need the other member of the pair.
#[doc(alias = "func_800F9488")]
pub fn enter_swap_state<
    W: PlayersState
        + ManagerWorld
        + MemberCameraWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + ScreenEffectWorld
        + TransitWorld
        + CutsceneWorld
        + VitalsWorld
        + UiWorld,
>(
    world: &mut W,
    state: SwapState,
) {
    let old = world.players().party.swap;
    if state == SwapState::Idle {
        leave_swap_state(world, old);
    }
    world.players_mut().party.swap = state;
    match state {
        SwapState::CoverHere | SwapState::RevealHere => enter_swap_here(world, state),
        SwapState::CoverAway | SwapState::TravelAway | SwapState::RevealAway => {
            enter_swap_away(world, state);
        }
        SwapState::CoverToFollower | SwapState::TravelToFollower | SwapState::RevealFollower => {
            enter_swap_to_follower(world, state)
        }
        SwapState::ClockworkBack | SwapState::HandBack => enter_swap_back(world, state),
        SwapState::CoverRegroup
        | SwapState::TravelRegroup
        | SwapState::RevealRegroup
        | SwapState::RegroupHere
        | SwapState::RejoinHere => enter_swap_regroup(world, state),
        SwapState::Reset
        | SwapState::Idle
        | SwapState::ClockworkEnds
        | SwapState::RegroupRequested
        | SwapState::RejoinRequested => {}
    }
}

/// The party's map the parked member was left in, asked of the member of the transformation.
fn warp_to_parked<W: PlayersState + TransitWorld>(world: &mut W, who: TransformationId) {
    let map = world.players().party.parked_map(who);
    world.request_warp(crate::world::manager::MapId(map as u16), 0, 0);
}

/// Swapping in this map: the cover (2) and the reveal (3).
fn enter_swap_here<
    W: PlayersState + ManagerWorld + MemberCameraWorld + PartyWorld + ScreenEffectWorld,
>(
    world: &mut W,
    state: SwapState,
) {
    let (character, id, other_id, other) = main_pair(world);
    if state == SwapState::CoverHere {
        let player = world.player_mut(character);
        player.set_control_lock(ControlLock::LISTENING);
        player.common.set_push_switches(0, 1);
        cover_screen(world, id);
    } else {
        world.set_main_player(other);
        park_member(world, character);
        unpark_player(world, other);
        reveal_screen(world, other_id);
    }
}

/// Swapping into another map: the cover (4), the travel (5) and the reveal (6).
fn enter_swap_away<
    W: PlayersState + ManagerWorld + MemberCameraWorld + ScreenEffectWorld + TransitWorld,
>(
    world: &mut W,
    state: SwapState,
) {
    let (character, id, other_id) = main_and_other(world);
    match state {
        SwapState::CoverAway => {
            world
                .player_mut(character)
                .set_control_lock(ControlLock::LISTENING);
            cover_screen(world, id);
        }
        SwapState::TravelAway => {
            let other_id =
                other_id.expect("enter_swap_state: the main player is neither Banjo nor Kazooie");
            world.players_mut().party.set_controlled(other_id, 1);
            world.player_mut(character).common.set_push_switches(0, 1);
            park_member(world, character);
            world.players_mut().party.set_controlled(id, 0);
            warp_to_parked(world, other_id);
        }
        _ => {
            world
                .player_mut(character)
                .set_control_lock(ControlLock::LISTENING);
            reveal_screen(world, id);
        }
    }
}

/// Swapping to the follower: the cover (7), the travel (8) and the reveal (9).
fn enter_swap_to_follower<W: PlayersState + ScreenEffectWorld + TransitWorld + CutsceneWorld>(
    world: &mut W,
    state: SwapState,
) {
    match state {
        SwapState::CoverToFollower => {
            let follower = world.players().party.follower_transformation();
            cover_screen(world, follower);
        }
        SwapState::TravelToFollower => {
            let follower = world.players().party.follower_transformation();
            world.players_mut().party.set_controlled(follower, 1);
            if !world.in_cutscene() {
                warp_to_parked(world, follower);
            }
        }
        _ => {
            let (character, id) = main_and_transformation(world);
            world
                .player_mut(character)
                .set_control_lock(ControlLock::LISTENING);
            reveal_screen(world, id);
        }
    }
}

/// The clockwork Kazooie hands back: the main player (10) or the slot the hand-back says (11)
/// plays, the other one goes.
fn enter_swap_back<W: PlayersState + PartyWorld>(world: &mut W, state: SwapState) {
    let (played, leaving) = if state == SwapState::ClockworkBack {
        let (character, _) = main_and_transformation(world);
        (
            character,
            world.players().slot_of(TransformationId::CLOCKWORK_KAZOOIE),
        )
    } else {
        let (to, from) = {
            let party = &world.players().party;
            (party.hand_back_to, party.hand_back_from)
        };
        (
            PlayerSlot(i32::from(to as u8)),
            PlayerSlot(i32::from(from as u8)),
        )
    };
    world.set_main_player(played);
    world.remove_player(leaving);
    world.player_mut(played).common.set_push_switches(1, 1);
}

/// Banjo and Kazooie together again: the cover (13), the travel (14), the reveal (15) and the
/// two ways of ending it in this map (16, 17).
fn enter_swap_regroup<
    W: PlayersState
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + ScreenEffectWorld
        + TransitWorld
        + VitalsWorld
        + UiWorld,
>(
    world: &mut W,
    state: SwapState,
) {
    match state {
        SwapState::CoverRegroup => {
            let (character, _) = main_and_transformation(world);
            world
                .player_mut(character)
                .set_control_lock(ControlLock::LISTENING);
            cover_screen(world, TransformationId::KAZOOIE);
        }
        SwapState::TravelRegroup => {
            world
                .players_mut()
                .party
                .set_controlled(TransformationId::BANJO, 1);
            warp_to_parked(world, TransformationId::BANJO);
        }
        SwapState::RevealRegroup => {
            let (character, _) = main_and_transformation(world);
            let other = world.spawn_partner(character);
            world.become_transformation(other, TransformationId::KAZOOIE);
            world.force_state(other, 1);
            let beside = place_beside(world, character);
            world.send_interrupt_at(other, PUT_AT_POINT, &beside);
            reveal_screen(world, TransformationId::BANJO);
        }
        SwapState::RegroupHere => {
            let kazooie = world.players().slot_of(TransformationId::KAZOOIE);
            let banjo = world.players().slot_of(TransformationId::BANJO);
            let kazooie_at = world.player(kazooie).position();
            let banjo_at = world.player(banjo).position();
            let spawn = if vec3::distance_squared(&kazooie_at, &banjo_at) < NEAR {
                kazooie_at
            } else {
                place_beside(world, banjo)
            };
            world.send_interrupt_at(kazooie, PUT_AT_POINT, &spawn);
            give_control(world, banjo);
        }
        _ => {
            let kazooie = world.players().slot_of(TransformationId::KAZOOIE);
            let banjo = world.players().slot_of(TransformationId::BANJO);
            world.remove_player(kazooie);
            world.set_shared_health(0);
            world.hold_health_display(false);
            world.set_main_player(banjo);
            unpark_player(world, banjo);
            world.send_interrupt(banjo, BACK_TOGETHER);
            world.player_mut(banjo).common.set_push_switches(1, 1);
        }
    }
}

/// Starts the swap: in this map when both are in the roster, else in the other (`func_800F9A6C`).
#[doc(alias = "func_800F9A6C")]
pub fn start_swap<
    W: PlayersState
        + ManagerWorld
        + MemberCameraWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + ScreenEffectWorld
        + TransitWorld
        + CutsceneWorld
        + VitalsWorld
        + UiWorld,
>(
    world: &mut W,
) {
    let state = if world.players().both_apart() {
        SwapState::CoverHere
    } else {
        SwapState::CoverAway
    };
    enter_swap_state(world, state);
}

/// A frame of the swap (`func_800F9C6C`): the state that waits for a screen goes on when the
/// screen is covered or uncovered; the travel states go on at once; the regroup requests go on
/// when the parked Banjo is in this map. Reset and idle do nothing.
#[doc(alias = "func_800F9C6C")]
pub fn poll_swap<
    W: PlayersState
        + ManagerWorld
        + MemberCameraWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + ScreenEffectWorld
        + TransitWorld
        + CutsceneWorld
        + VitalsWorld
        + UiWorld,
>(
    world: &mut W,
) {
    let current = world.players().party.swap;
    let next = match current {
        SwapState::CoverHere if !world.transition_covers_screen() => SwapState::RevealHere,
        SwapState::CoverAway if !world.transition_covers_screen() => SwapState::TravelAway,
        SwapState::CoverToFollower if !world.transition_covers_screen() => {
            SwapState::TravelToFollower
        }
        SwapState::CoverRegroup if !world.transition_covers_screen() => SwapState::TravelRegroup,
        SwapState::RevealHere
        | SwapState::RevealAway
        | SwapState::RevealFollower
        | SwapState::RevealRegroup
            if world.transition_finished() =>
        {
            SwapState::Idle
        }
        SwapState::TravelAway => SwapState::RevealAway,
        SwapState::TravelToFollower => SwapState::RevealFollower,
        SwapState::TravelRegroup => SwapState::RevealRegroup,
        SwapState::ClockworkBack
        | SwapState::HandBack
        | SwapState::RegroupHere
        | SwapState::RejoinHere => SwapState::Idle,
        SwapState::ClockworkEnds => {
            let follower = world.players().party.follower_transformation();
            if world.players().slot_of(follower) == PlayerSlot::NONE {
                SwapState::CoverToFollower
            } else {
                SwapState::ClockworkBack
            }
        }
        SwapState::RegroupRequested | SwapState::RejoinRequested => {
            let parked = i32::from(world.players().party.parked_map(TransformationId::BANJO));
            if parked != i32::from(world.current_map().0) {
                if world.players().party.swap == SwapState::RegroupRequested {
                    SwapState::CoverRegroup
                } else {
                    return;
                }
            } else if world.players().party.swap == SwapState::RegroupRequested {
                SwapState::RegroupHere
            } else {
                SwapState::RejoinHere
            }
        }
        _ => return,
    };
    enter_swap_state(world, next);
}

/// One frame of the party (`func_800F9198`): the first frame clears the three bytes and marks the
/// flags reset; then the swap goes on.
#[doc(alias = "func_800F9198")]
pub fn update_party<
    W: PlayersState
        + ManagerWorld
        + MemberCameraWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + ScreenEffectWorld
        + TransitWorld
        + CutsceneWorld
        + VitalsWorld
        + UiWorld,
>(
    world: &mut W,
) {
    let party = &mut world.players_mut().party;
    if !party.flags_reset {
        party.set_byte(PartyByte::MemberDied, 0);
        party.set_byte(PartyByte::DeathHandled, 0);
        party.set_byte(PartyByte::EnteredWhereLeft, 0);
        party.flags_reset = true;
    }
    poll_swap(world);
}

/// What the swap's request of a regroup needs of the map beside the cutscene's services: declared
/// by the rest of `g1/party_members` (narrow; the owner is `world::scene`, whose
/// `SceneWorld::refresh_map_sections` this is).
pub trait RegroupWorld {
    /// `func_800BEAF4`. Refreshes the map's sections.
    fn refresh_map_sections(&mut self);
}

impl Party {
    /// Resets the swap: the state 0 (no action).
    #[doc(alias = "func_800F9A24")]
    pub fn reset_swap(&mut self) {
        self.swap = SwapState::Reset;
    }

    /// Restarts the swap: the state 0, then idle (1; no action after a reset).
    #[doc(alias = "func_800F9A44")]
    pub fn restart_swap(&mut self) {
        self.swap = SwapState::Reset;
        self.swap = SwapState::Idle;
    }

    /// The clockwork Kazooie's end is over: the state 12 (no action).
    #[doc(alias = "func_800F9ADC")]
    pub fn end_clockwork_kazooie(&mut self) {
        self.swap = SwapState::ClockworkEnds;
    }

    /// A rejoin is requested while the party swaps: the state 19 (no action).
    #[doc(alias = "func_800F9C38")]
    pub fn request_rejoin(&mut self) {
        if self.mode == PartyMode::SWAPPING {
            self.swap = SwapState::RejoinRequested;
        }
    }
}

/// Hands the main player's role back from the slot `from` to the slot `to`: both are kept as
/// their low bytes, and the state 11 runs its entry (`func_800F9AAC`).
#[doc(alias = "func_800F9AAC")]
pub fn hand_back<W: PlayersState + PartyWorld>(world: &mut W, from: PlayerSlot, to: i32) {
    let party = &mut world.players_mut().party;
    party.hand_back_from = from.0 as i8;
    party.hand_back_to = to as i8;
    party.swap = SwapState::HandBack;
    enter_swap_back(world, SwapState::HandBack);
}

/// The clockwork Kazooie is gone: the follower's player is the main player, its parked member
/// goes, and it pushes and is pushed again (`func_800F9AFC`).
#[doc(alias = "func_800F9AFC")]
pub fn return_from_clockwork_kazooie<W: PlayersState + PartyWorld>(world: &mut W) {
    let follower = world.players().party.follower_transformation();
    let slot = world.players().slot_of(follower);
    give_control(world, slot);
}

/// The clockwork Kazooie hands back to the main player: it is made the main player again, pushes
/// and is pushed, and the clockwork Kazooie's player is marked as leaving at the end of the
/// update ([`crate::actors::player::Players::mark_leaving`], `func_800F82C0`; `func_800F9B54`).
///
/// # Panics
///
/// "hand_back_from_clockwork_kazooie: no clockwork Kazooie plays" where the roster holds none
/// (the original marks the slot -1, a write beside its array; glitch candidate).
#[doc(alias = "func_800F9B54")]
pub fn hand_back_from_clockwork_kazooie<W: PlayersState + PartyWorld>(world: &mut W) {
    let main = world.players().main();
    let clockwork = world.players().slot_of(TransformationId::CLOCKWORK_KAZOOIE);
    assert!(
        clockwork != PlayerSlot::NONE,
        "hand_back_from_clockwork_kazooie: no clockwork Kazooie plays"
    );
    world.set_main_player(main);
    world.player_mut(main).common.set_push_switches(1, 1);
    world.players_mut().mark_leaving(clockwork);
}

/// The cutscene returns to the parked clockwork Kazooie (`func_800F9BA4`).
#[doc(alias = "func_800F9BA4")]
pub fn leave_clockwork_kazooie_cutscene<W: CutsceneWorld>(world: &mut W) {
    world.return_to_parked_member(i32::from(TransformationId::CLOCKWORK_KAZOOIE.0));
}

/// Requests a regroup while the party swaps outside a cutscene: from the states before the regroup
/// (0 to 12) the map's sections are refreshed and the state 18 is entered (no action); in the
/// regroup's own states nothing happens (`func_800F9BC4`).
#[doc(alias = "func_800F9BC4")]
pub fn request_regroup<W: PlayersState + CutsceneWorld + RegroupWorld>(world: &mut W) {
    if world.players().party.mode != PartyMode::SWAPPING || world.in_cutscene() {
        return;
    }
    if (world.players().party.swap as u8) < SwapState::CoverRegroup as u8 {
        world.refresh_map_sections();
        world.players_mut().party.swap = SwapState::RegroupRequested;
    }
}
