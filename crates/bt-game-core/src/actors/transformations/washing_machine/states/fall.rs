//! The washing machine's fall (`bs/washer.c`, state 0x36): the fall and the landing, then back to
//! the idle (or to the drone's transformation).

use super::{
    ControllerSetup, JUMP_ANIMATION, WasherBounds, animation_stopped, apply_stick_speed,
    enter_washer_session, leave_washer_session, level_out, phase, row, set_turning,
    start_controller, update_washer_session, washer_interrupt,
};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::FallPhase;
use bt_render::animation::controller::PlaybackType;

/// The fall's exit (`func_808008BC_bswasher`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_808008BC_bswasher")]
pub fn fall_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    level_out(world, player);
    leave_washer_session(world, player);
}

/// The fall's enter (`func_808008F4_bswasher`): the jump's animation stopped at its start, the
/// modes, the phase 0.
#[doc(alias = "func_808008F4_bswasher")]
pub fn fall_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    start_controller(
        world,
        player,
        ControllerSetup {
            animation: JUMP_ANIMATION,
            smooth: true,
            subrange: None,
            duration_first: None,
            start: Some(0.5036),
            duration_last: Some(0.7),
            playback: PlaybackType::Stopped,
        },
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    set_turning(world, player);
    world.player_mut(player).scratch.words[0] = FallPhase::Falling as u32;
}

/// The fall's update (`func_8080099C_bswasher`): the phases wait for the landing and let the
/// animation play out; on the ground the drone's transformation or the idle follow.
#[doc(alias = "func_8080099C_bswasher")]
pub fn fall_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    apply_stick_speed(world, player);
    match FallPhase::of(phase(&world.player(player).scratch)) {
        Some(FallPhase::Falling) => {
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                block.animation.set_end(0.706);
                block.scratch.words[0] = FallPhase::Landing as u32;
            }
        }
        Some(FallPhase::Landing) => {
            if world.player(player).is_stable() {
                world.settle_steps(player);
                let block = world.player_mut(player);
                block.physics.set_target_speed(0.0);
                block.animation.set_end_and_duration(1.0, 1.0);
                block.scratch.words[0] = FallPhase::Landed as u32;
            }
        }
        // The original's `case 1` falls into `case 2`, which does nothing.
        Some(FallPhase::Landed) | None => {}
    }
    let block = world.player(player);
    if block.is_stable()
        && (block.stick.zone() > StickZone::Dead
            || (phase(&block.scratch) == FallPhase::Landed as u32
                && animation_stopped(world, player)))
    {
        next = if world.player(player).flags.get(PlayerFlagId::SQUASH_IMMUNE) != 0 {
            world.request_drone(player, DroneRequest::Transform)
        } else {
            PlayerStateId::WASHER_IDLE
        };
    }
    update_washer_session(world, player);
    world.set_state(player, next);
}

/// The fall's row of the state table (`bswasher_entrypoint_3`).
#[doc(alias = "bswasher_entrypoint_3")]
pub fn fall_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, fall_exit, fall_enter, fall_update, washer_interrupt)
}
