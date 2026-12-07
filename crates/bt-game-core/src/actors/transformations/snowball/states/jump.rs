//! The snowball's jump (`bs/snowball.c`, state 0x17F): releasing A cuts it short; landing rolls
//! on.
use super::{
    JUMP_BUTTON, ROLL_ANIMATION, SnowballBounds, apply_stick_speed, enter_snowball_session,
    leave_snowball_session, level_out, play_loop_smooth, row, set_turning, snowball_interrupt,
    sync_roll_animation, update_snowball_session,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use bt_render::animation::controller::PlaybackType;

/// The jump's speed up and its gravity.
const JUMP_SPEED: f32 = 693.5;
const JUMP_GRAVITY: f32 = -2400.0;
/// How far above the floor the ball counts as about to land.
const LANDING_HEIGHT: i32 = 200;

/// The jump's exit (`func_8080089C_bssnowball`; `baphysics_reset_gravity` gets the player).
#[doc(alias = "func_8080089C_bssnowball")]
pub fn jump_exit<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    level_out(world, player);
    leave_snowball_session(world, player);
}

/// The jump's enter (`func_808006BC_bssnowball`): the fall's animation, modes and turning; the
/// stick's heading, the speed the stick asks for and a jump of 693.5.
#[doc(alias = "func_808006BC_bssnowball")]
pub fn jump_enter<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    enter_snowball_session(world, player);
    play_loop_smooth(world, player, ROLL_ANIMATION, 10.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(14),
    );
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
    set_turning(world, player);
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    apply_stick_speed(world, player, true);
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    block.physics.set_vertical_velocity(JUMP_SPEED);
    block.physics.set_gravity(JUMP_GRAVITY);
    world.play_hop_cycle(player, 1.35, 1.45);
}

/// The jump's update (`func_808007D8_bssnowball`): the stick's speed, the roll animation, the
/// gravity let go when A is while the ball rises, the landing; on the floor the ball rolls on.
#[doc(alias = "func_808007D8_bssnowball")]
pub fn jump_update<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_stick_speed(world, player, true);
    sync_roll_animation(world, player);
    if world.button_released(player, JUMP_BUTTON)
        && world.player(player).physics.vertical_velocity() > 0.0
    {
        world.reset_gravity(player);
    }
    if world.about_to_land(player, LANDING_HEIGHT) {
        // The original passes its `next_state` local, still 0.
        world.align_to_floor(player);
    }
    if world.player(player).is_stable() {
        world.settle_steps(player);
        next = PlayerStateId::SNOWBALL_ROLL;
    }
    update_snowball_session(world, player);
    world.set_state(player, next);
}

/// The jump's row of the state table (`bssnowball_entrypoint_6`).
#[doc(alias = "bssnowball_entrypoint_6")]
pub fn jump_hook<W: SnowballBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jump_exit,
        jump_enter,
        jump_update,
        snowball_interrupt,
    )
}
