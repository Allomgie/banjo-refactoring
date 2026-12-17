//! `actors::player::states::answers`: the narrow cut of [`StateMachineWorld`] that the walking, the
//! jumping and the drone states ask (follow-up N2, drone seams).
//!
//! Three families (`walk`, `jump` and `drone`) declared the same few state-machine answers each in
//! its own service trait: the three answers to an interrupt, the drone state of a request and the
//! two decisions of the walk's tail. They are the original's own callees (one method each), so they
//! are declared once here; a verification adapter answers each by a stub at the callee's address,
//! and the concrete world implements the trait by forwarding to [`StateMachineWorld`].

use crate::actors::player::state_machine::DroneRequest;
#[cfg(doc)]
use crate::actors::player::state_machine::StateMachineWorld;
use crate::actors::player::{PlayerSlot, PlayerStateId};

/// What the walking, jumping and drone states ask of the state machine: one method per original
/// callee. The narrow cut of `StateMachineWorld` (note 12) that the concrete world implements by
/// forwarding.
pub trait StateAnswers {
    /// `func_80099B94`. The answer most states give to an interrupt. As
    /// `StateMachineWorld::answer_interrupt`.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The answer of the states that take none now. As
    /// `StateMachineWorld::answer_interrupt_later`.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
    /// `func_8009AB78`. The answer of an interrupt of a state that can carry. As
    /// `StateMachineWorld::answer_interrupt_carrying`.
    fn answer_interrupt_carrying(&mut self, player: PlayerSlot);
    /// `_badrone_entrypoint_24` ([`DroneRequest::Look`]) and `_badrone_entrypoint_25`
    /// ([`DroneRequest::Slide`]): the drone state for a request. As
    /// `StateMachineWorld::drone_state`.
    fn drone_state(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId;
    /// `func_800A02DC`. The state the player's flags ask for instead of `state`. As
    /// `StateMachineWorld::state_from_flags`.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_800A04F4` (`in_air`) and `func_800A055C` (not): the state a press of the attack
    /// button starts; `state` where none. As `StateMachineWorld::attack_state`.
    fn attack_state(
        &mut self,
        player: PlayerSlot,
        state: PlayerStateId,
        in_air: bool,
    ) -> PlayerStateId;
}
