//! The by-slot interface: tests of the state machine, the flags and the effects.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/api_by_slot.md` fills it in
//! its own steps. Wave 4c's step K1a ports [`is_coughing`] (`func_800F6604`), [`has_flag_17`]
//! (`func_800F690C`) and [`state_has_interrupt_hook`] (`func_800F6C1C`). Wave 4c's step K1b adds
//! [`in_first_person_family`] (`func_800F6720`).
//!
//! Equivalence decisions: [`has_flag_17`] returns the flag's byte as it is (the original has no
//! `return`: the callee's result stays in the register; the plan's `bool` would lose the raw
//! values of the flag block \[O1\]).

use crate::actors::player::PlayerFlagId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::StateClass;
use crate::actors::player::StateScript;
use crate::actors::player::effects::cough::CoughState;
use crate::actors::player::state_machine::StateTableWorld;

/// Whether the player is coughing (its cough's state is on).
#[doc(alias = "func_800F6604")]
pub fn is_coughing<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).cough.state() == CoughState::ON.0
}

/// The flag 0x17 (the first-person view) of the player, as the byte stored.
#[doc(alias = "func_800F690C")]
pub fn has_flag_17<W: PlayersState>(world: &W, player: PlayerSlot) -> u8 {
    world
        .player(player)
        .flags
        .get(PlayerFlagId::FIRST_PERSON_VIEW)
}

/// Whether the player's current state has an interrupt hook (the state table's getter hands out
/// one for the interrupt script).
#[doc(alias = "func_800F6C1C")]
pub fn state_has_interrupt_hook<W: PlayersState + StateTableWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let current = world.player(player).state.current();
    world.state_hook(current, StateScript::Interrupt).is_some()
}

/// Whether the player's state is of the class 9 (the flight) or has the trait 0x4000 (the bee in
/// the air): the first person's family of states. Both tests read the state table of the roster.
#[doc(alias = "func_800F6720")]
pub fn in_first_person_family<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let table = &world.players().state_table;
    let player = world.player(player);
    player.state.current_is(table, StateClass::FLY) || player.in_trait_4000_state(table)
}
