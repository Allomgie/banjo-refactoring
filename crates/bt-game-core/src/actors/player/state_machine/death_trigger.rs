//! The death trigger (`DeathTrigger`, `core2/1E6B700.c`).
//!
//! The byte at +0x4C of a player: it fires once when the player dies, after the cutscene that may
//! run. Step 4c K0-D declared the block; wave 4c's rest of `g3/control` ports its functions:
//! [`release_death_trigger`] (`func_80091EA8`), [`reset_death_trigger`] (`func_80091EC8`),
//! [`signal_death`] (`func_80091EF0`), [`update_death_trigger`] (`func_80091F30`),
//! [`set_death_trigger`] (`func_80091F74`) and [`no_cutscene`] (`func_80091FE4`). The size
//! function and the empty free (`func_80091EA0`, `func_80091E18`) are dropped (D-20).
//!
//! Equivalence decisions:
//!
//! * Every state change goes through [`set_death_trigger`], as in the original. Firing is the one
//!   with side effects: if the party has handled a death already (its byte `death_handled` is not
//!   0) nothing at all happens, the byte keeps its state; else the party's byte becomes 1, every
//!   actor gets the message 0x96 (`PLAYER_DIED`) with the player's slot, and if no actor answers
//!   (the reply 0) the map is left (`return_to_map`). The store of the trigger's byte is last.
//! * The world functions of the original ("a cutscene runs", the broadcast, the return to the
//!   map) are the narrow [`DeathWorld`], implemented for every world that has the actor
//!   framework, the cutscene's and the transit's services; the party's byte is the roster's own
//!   (`Players::party`).
//! * The byte is closed to four values (Q-4c3-6): the writers store literals.
//! * [`set_death_trigger`] and [`no_cutscene`] are `pub` (the plan: private) so that the oracle
//!   can call them: both are one original function each.

use crate::actors::framework::messages::{Message, broadcast};
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::party::PartyByte;
use crate::actors::player::{PlayerSlot, PlayersState};
use crate::subsystems::cutscene::CutsceneWorld;
use crate::world::transit::TransitWorld;

/// control T2. +0x4C, 1 byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct DeathTrigger {
    pub state: DeathTriggerState,
}

/// control T2. The byte of the block +0x4C \[O2: closed, the four writers store literals\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum DeathTriggerState {
    #[default]
    Released = 0,
    Idle = 1,
    AwaitingCutsceneEnd = 2,
    Fired = 3,
}

/// The message every actor gets when the player's death fires (the original's literal 0x96).
const PLAYER_DIED: Message = Message(0x96);

/// What the death trigger asks of the world, in the original's own calls.
pub trait DeathWorld {
    /// `func_800DB9B0`. Whether a cutscene runs.
    fn cutscene_in_progress(&mut self) -> bool;
    /// `func_80101238` with the message 0x96 and the slot. The first positive reply of the
    /// actors, 0 if there is none.
    fn broadcast_player_died(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A05DC`. Leaves the map for the player's death (`TransitWorld::return_to_map`).
    fn return_after_death(&mut self, player: PlayerSlot);
}

impl<W: ActorWorld + CutsceneWorld + TransitWorld> DeathWorld for W {
    fn cutscene_in_progress(&mut self) -> bool {
        CutsceneWorld::in_cutscene(self)
    }
    fn broadcast_player_died(&mut self, player: PlayerSlot) -> i32 {
        broadcast(self, PLAYER_DIED, player.0)
    }
    fn return_after_death(&mut self, player: PlayerSlot) {
        TransitWorld::return_to_map(self, player);
    }
}

/// The bounds of the death trigger's functions: the roster and [`DeathWorld`].
pub trait DeathBounds: PlayersState + DeathWorld {}
impl<W: PlayersState + DeathWorld> DeathBounds for W {}

/// Whether no cutscene runs (`func_80091FE4`).
#[doc(alias = "func_80091FE4")]
pub fn no_cutscene<W: DeathBounds>(world: &mut W) -> bool {
    !world.cutscene_in_progress()
}

/// Changes the byte of the death trigger (`func_80091F74`). Firing is the only change with
/// effects: it does nothing at all if the party has handled a death already; else it marks the
/// death handled, tells every actor and, if none answers, leaves the map; then the byte is stored.
#[doc(alias = "func_80091F74")]
pub fn set_death_trigger<W: DeathBounds>(
    world: &mut W,
    player: PlayerSlot,
    state: DeathTriggerState,
) {
    if state == DeathTriggerState::Fired {
        if world.players().party.byte(PartyByte::DeathHandled) != 0 {
            return;
        }
        world
            .players_mut()
            .party
            .set_byte(PartyByte::DeathHandled, 1);
        if world.broadcast_player_died(player) == 0 {
            world.return_after_death(player);
        }
    }
    world.player_mut(player).death_trigger.state = state;
}

/// Starts the trigger: the byte is 0, then idle (`func_80091EC8`).
#[doc(alias = "func_80091EC8")]
pub fn reset_death_trigger<W: DeathBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).death_trigger.state = DeathTriggerState::Released;
    set_death_trigger(world, player, DeathTriggerState::Idle);
}

/// Releases the trigger when the player is freed (`func_80091EA8`).
#[doc(alias = "func_80091EA8")]
pub fn release_death_trigger<W: DeathBounds>(world: &mut W, player: PlayerSlot) {
    set_death_trigger(world, player, DeathTriggerState::Released);
}

/// The player dies (`func_80091EF0`): the trigger fires at once without a cutscene, else it waits
/// for the cutscene's end.
#[doc(alias = "func_80091EF0")]
pub fn signal_death<W: DeathBounds>(world: &mut W, player: PlayerSlot) {
    let state = if no_cutscene(world) {
        DeathTriggerState::Fired
    } else {
        DeathTriggerState::AwaitingCutsceneEnd
    };
    set_death_trigger(world, player, state);
}

/// The frame's update (`func_80091F30`): a trigger that waits for the cutscene's end fires once
/// none runs.
#[doc(alias = "func_80091F30")]
pub fn update_death_trigger<W: DeathBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).death_trigger.state == DeathTriggerState::AwaitingCutsceneEnd
        && no_cutscene(world)
    {
        set_death_trigger(world, player, DeathTriggerState::Fired);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_of_a_death_is_0x96() {
        assert_eq!(PLAYER_DIED, Message(0x96));
    }

    #[test]
    fn the_states_are_the_bytes_the_original_stores() {
        assert_eq!(DeathTriggerState::Released as u8, 0);
        assert_eq!(DeathTriggerState::Idle as u8, 1);
        assert_eq!(DeathTriggerState::AwaitingCutsceneEnd as u8, 2);
        assert_eq!(DeathTriggerState::Fired as u8, 3);
        assert_eq!(DeathTrigger::default().state, DeathTriggerState::Released);
    }
}
