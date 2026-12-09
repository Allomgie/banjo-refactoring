//! `actors::player::states::silo_wait` (TU `bs/silowait.c`, overlay `bssilowait`): the wait of the player
//! while a silo's cutscene runs. One state (0x42): the player stands in a loop animation with its control
//! mask narrowed, no shadow, no velocity and no gravity, and does nothing in the update; the interrupt
//! hook leaves the state for the standing state on the interrupt 0x90 and defers every other interrupt.
//!
//! The state has no memory of its own (the scratch is not used). The enter's gravity and terminal velocity
//! are written straight to 0 and the exit puts the defaults back (the movement's reset functions).
//!
//! Equivalence decisions:
//! - The interrupt requests the standing state and then stores the answer, as the original does. The real `bs_setState` runs the exit hook of this state (`func_80800000_bssilowait`: shadow, control mask, gravity, terminal velocity: none of them the answer) and the enter hook of the standing state; neither reads or writes the reply, so the order is not observable, and the port keeps the original's anyway.
//! - The enter, update and exit hooks (`func_8080003C_bssilowait`, `func_80800120_bssilowait`,
//!   `func_80800000_bssilowait`) are declared `int` without a `return` in the original; no caller reads
//!   their results, and the port returns nothing.

use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::movement::physics::{reset_gravity, reset_terminal_velocity};
use crate::actors::player::{
    ControlMask, InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateHook, StateScript, TurnMode, YawUpdateMode,
};

/// The animation the silo's wait loops.
const WAIT_ANIMATION: i32 = 0x6F;
/// The duration of the wait animation's loop, in seconds.
const WAIT_DURATION: f32 = 5.5;
/// The control mask the wait pushes: the model is drawn and the movement and the animation run, nothing
/// else.
const WAIT_CONTROL_MASK: ControlMask = ControlMask(0x33);
/// The interrupt that ends the wait (the silo's cutscene is over).
const SILO_DONE_INTERRUPT: InterruptId = InterruptId(0x90);
/// The standing state, the wait's way out.
const STAND_STATE: PlayerStateId = PlayerStateId(1);

/// What the wait asks of other owners' code: one method per original callee that is not a block of the
/// player (the verification adapter answers each by a stub at the callee's address). A narrow trait of this
/// unit.
pub trait SiloWaitServices {
    /// `func_8009FFD8`. Sets the animation's, the yaw's, the turn's and the physics' mode at once.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `bs_setState`. Asks for a state; `NONE` stays.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_80099AA8`. The interrupt hook of the states that take none now: some codes are queued, some
    /// answered, the rest ignored.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
}

/// The bound of the wait's states: the animation, the movement's defaults and the wait's services.
pub trait SiloWaitBounds: AnimationBounds + MovementDataAccess + SiloWaitServices {}

impl<W> SiloWaitBounds for W where W: AnimationBounds + MovementDataAccess + SiloWaitServices {}

/// The row of the state: the exit, the enter, the update and the interrupt hook.
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    match script {
        StateScript::Exit => Some(exit),
        StateScript::Enter => Some(enter),
        StateScript::Update => Some(update),
        StateScript::Interrupt => Some(interrupt),
    }
}

/// The wait's enter (`func_8080003C_bssilowait`): the loop, the modes, no speed, no velocity, no gravity,
/// no terminal velocity, the narrowed control mask and no shadow.
#[doc(alias = "func_8080003C_bssilowait")]
pub fn silo_wait_enter<W: SiloWaitBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop(&settings, WAIT_ANIMATION, WAIT_DURATION);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    let block = world.player_mut(player);
    block.physics.set_target_speed(0.0);
    block.physics.set_velocity(None);
    block.physics.set_gravity(0.0);
    block.physics.set_terminal_velocity(0.0);
    block.control_mask.push(WAIT_CONTROL_MASK);
    block.model.set_shadow_enabled(0);
}

/// The wait's update (`func_80800120_bssilowait`): nothing.
#[doc(alias = "func_80800120_bssilowait")]
pub fn silo_wait_update<W: SiloWaitBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The wait's exit (`func_80800000_bssilowait`): the shadow back, the control mask popped, the gravity and
/// the terminal velocity back to the defaults.
#[doc(alias = "func_80800000_bssilowait")]
pub fn silo_wait_exit<W: SiloWaitBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.model.set_shadow_enabled(1);
    block.control_mask.pop();
    reset_gravity(world, player);
    reset_terminal_velocity(world, player);
}

/// The wait's interrupt (`func_808000D0_bssilowait`): the silo's end changes to the standing state and is
/// answered "taken"; every other interrupt is deferred.
#[doc(alias = "func_808000D0_bssilowait")]
pub fn silo_wait_interrupt<W: SiloWaitBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == SILO_DONE_INTERRUPT {
        world.set_state(player, STAND_STATE);
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::ACCEPTED);
    } else {
        world.answer_interrupt_later(player);
    }
}

/// The wait's row (`bssilowait_entrypoint_0`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bssilowait_entrypoint_0")]
pub fn silo_wait_hook<W: SiloWaitBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        silo_wait_exit,
        silo_wait_enter,
        silo_wait_update,
        silo_wait_interrupt,
    )
}

#[cfg(test)]
mod tests;
