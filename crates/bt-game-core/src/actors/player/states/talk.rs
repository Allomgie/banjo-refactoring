//! `actors::player::states::talk` (TU `bs/talk.c`, overlay `bstalk`): the player talks. One state (0x3C): on
//! entering, the player stops, turns to what it talks to (the common state's talk target) and loops its
//! look animation; the state ends when the dialog is over. The state's scratch word 0 says whether the
//! dialog goes on: the enter sets it, the interrupt 8 (the dialog's end) sets it again, and every update
//! that finds it clear leaves for the standing state; each update clears it.
//!
//! Equivalence decisions:
//! - The update clears word 0 and then requests the next state, as the original does. The real `bs_setState`
//!   runs this state's exit (empty) and the standing state's enter; the order is the original's, and the
//!   word is the talk's own, which the empty exit does not read.
//! - `func_800A0110` (the look animation) is called with the controller only, a K&R call without the
//!   player; the port passes the player. The turn to the target stores the yaw through an `s32` local of the
//!   original (its bits); the port keeps the float, and 0.0 when the target is the player's own position
//!   (`func_800F1E6C` stores 0.0 then).
//! - The exit (`bstalk_entrypoint_2`) is empty.

use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_render::animation::controller::PlaybackType;

/// The interrupt that says the dialog is over.
const DIALOG_DONE_INTERRUPT: InterruptId = InterruptId::TALK;
/// The standing state, the way out of the talk.
const STAND_STATE: PlayerStateId = PlayerStateId(1);

/// What the talk asks of other owners' code: one method per original callee that is not a block of the
/// player. A narrow trait of this unit.
pub trait TalkServices {
    /// `func_800A0110`. Plays the animation of the look the player's form has, over its duration (the
    /// original is called with the controller only, \[D\]).
    fn apply_look_animation(&mut self, player: PlayerSlot);
    /// `bs_setState`. Asks for a state; `NONE` stays.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
}

/// The bound of the talk's state: the animation and the talk's services.
pub trait TalkBounds: AnimationBounds + TalkServices {}

impl<W> TalkBounds for W where W: AnimationBounds + TalkServices {}

/// Whether the dialog goes on (word 0).
fn talk_continues(scratch: &StateScratch) -> bool {
    scratch.words[0] != 0
}

fn set_talk_continues(scratch: &mut StateScratch, continues: bool) {
    scratch.words[0] = u32::from(continues);
}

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

/// The talk's enter (`bstalk_entrypoint_0`): the look animation in a loop, the turn to the talk target, the
/// modes, no speed, and the dialog goes on.
#[doc(alias = "bstalk_entrypoint_0")]
pub fn talk_enter<W: TalkBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .reset(&settings);
    world.apply_look_animation(player);
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    let position = block.position.get();
    let target = block.common.talk_target();
    let yaw = yaw_towards_point(&position, &target).unwrap_or(0.0);
    block.yaw.set_ideal(yaw);
    block
        .animation
        .set_update_mode(PlayerAnimUpdateMode::NORMAL);
    block.yaw.set_update_mode(YawUpdateMode(1));
    block.turn_control.set_mode(TurnMode(3));
    set_physics_mode(world, player, PlayerPhysicsMode(2));
    let block = world.player_mut(player);
    block.physics.set_target_speed(0.0);
    set_talk_continues(&mut block.scratch, true);
}

/// The talk's update (`bstalk_entrypoint_1`): the standing state once the dialog is over (word 0 clear);
/// the word is cleared every frame, only the interrupt 8 sets it again.
#[doc(alias = "bstalk_entrypoint_1")]
pub fn talk_update<W: TalkBounds>(world: &mut W, player: PlayerSlot) {
    let scratch = &mut world.player_mut(player).scratch;
    let done = !talk_continues(scratch);
    set_talk_continues(scratch, false);
    world.set_state(
        player,
        if done {
            STAND_STATE
        } else {
            PlayerStateId::NONE
        },
    );
}

/// The talk's exit (`bstalk_entrypoint_2`): nothing.
#[doc(alias = "bstalk_entrypoint_2")]
pub fn talk_exit<W: TalkBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The talk's interrupt (`bstalk_entrypoint_4`): the dialog's end is answered "taken" and lets the dialog
/// go on for one more update; every other interrupt is answered as a state does.
#[doc(alias = "bstalk_entrypoint_4")]
pub fn talk_interrupt<W: TalkBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == DIALOG_DONE_INTERRUPT {
        let block = world.player_mut(player);
        set_talk_continues(&mut block.scratch, true);
        block.state.set_reply(InterruptReply::ACCEPTED);
        return;
    }
    world.answer_interrupt(player);
}

/// The talk's row (`bstalk_entrypoint_3`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bstalk_entrypoint_3")]
pub fn talk_hook<W: TalkBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, talk_exit, talk_enter, talk_update, talk_interrupt)
}

#[cfg(test)]
mod tests;
