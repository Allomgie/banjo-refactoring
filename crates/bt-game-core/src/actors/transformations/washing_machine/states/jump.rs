//! The washing machine's jump (`bs/washer.c`, state 0x35): releasing A cuts it short; landing
//! leads to the walk or the idle, Z shoots.

use super::{
    ControllerSetup, JUMP_ANIMATION, JUMP_BUTTON, SHOT_BUTTON, WasherBounds, animation_stopped,
    apply_stick_speed, enter_washer_session, leave_washer_session, level_out, phase, row,
    set_turning, start_controller, update_washer_session, washer_interrupt,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::JumpPhase;
use bt_render::animation::controller::PlaybackType;

/// The jump's speed up and its gravity.
const JUMP_SPEED: f32 = 693.5;
const JUMP_GRAVITY: f32 = -2400.0;

/// The jump's exit (`func_80800E74_bswasher`; `baphysics_reset_gravity()` gets the player).
#[doc(alias = "func_80800E74_bswasher")]
pub fn jump_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    level_out(world, player);
    leave_washer_session(world, player);
}

/// The jump's enter (`func_80800B08_bswasher`): the jump's animation played once from its start,
/// the stick's heading, the speed the stick asks for and a jump of 693.5.
#[doc(alias = "func_80800B08_bswasher")]
pub fn jump_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    start_controller(
        world,
        player,
        ControllerSetup {
            animation: JUMP_ANIMATION,
            smooth: false,
            subrange: Some((0.0, 0.5)),
            duration_first: Some(1.0),
            start: Some(0.15),
            duration_last: None,
            playback: PlaybackType::Once,
        },
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(6),
    );
    set_turning(world, player);
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    apply_stick_speed(world, player);
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    block.physics.set_vertical_velocity(JUMP_SPEED);
    block.physics.set_gravity(JUMP_GRAVITY);
    world.play_hop_cycle(player, 1.35, 1.45);
    world.player_mut(player).scratch.words[0] = JumpPhase::Rising as u32;
}

/// The jump's update (`func_80800C70_bswasher`): the gravity is let go when the button is; the
/// phases follow the animation to the landing; on the ground the walk or the idle follow and the
/// button jumps again; Z shoots in any phase.
#[doc(alias = "func_80800C70_bswasher")]
pub fn jump_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_stick_speed(world, player);
    if world.button_released(player, JUMP_BUTTON)
        && world.player(player).physics.vertical_velocity() > 0.0
    {
        world.reset_gravity(player);
    }
    match JumpPhase::of(phase(&world.player(player).scratch)) {
        Some(JumpPhase::Rising) => {
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(1.0, 0.7);
                block.scratch.words[0] = JumpPhase::Landing as u32;
            } else if animation_stopped(world, player) {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(0.706, 3.0);
                block.scratch.words[0] = JumpPhase::Hanging as u32;
            }
        }
        Some(JumpPhase::Hanging) => {
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(1.0, 1.0);
                block.scratch.words[0] = JumpPhase::Landing as u32;
            }
        }
        Some(JumpPhase::Landing) => {
            world.align_to_floor(player);
            if world.player(player).is_stable() {
                world.settle_steps(player);
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(1.0, 1.0);
                block.scratch.words[0] = JumpPhase::Landed as u32;
            }
        }
        Some(JumpPhase::Landed) => {
            world.player_mut(player).turn_control.set_mode(TurnMode(3));
            world.align_to_floor(player);
            if world.player(player).physics.horizontal_speed() > 0.0 {
                next = PlayerStateId::WASHER_WALK;
            } else if animation_stopped(world, player) {
                next = PlayerStateId::WASHER_IDLE;
            }
            if world.button_pressed(player, JUMP_BUTTON) {
                next = PlayerStateId::WASHER_JUMP;
            }
        }
        None => {}
    }
    if world.button_pressed(player, SHOT_BUTTON) {
        next = PlayerStateId::WASHER_SHOOT;
    }
    update_washer_session(world, player);
    world.set_state(player, next);
}

/// The jump's row of the state table (`bswasher_entrypoint_4`).
#[doc(alias = "bswasher_entrypoint_4")]
pub fn jump_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, jump_exit, jump_enter, jump_update, washer_interrupt)
}
