//! The snowball's fall (`bs/snowball.c`, state 0x180): the roll's animation held while the ball
//! falls; the landing rolls on.
use super::{
    ROLL_ANIMATION, SnowballBounds, apply_stick_speed, enter_snowball_session,
    leave_snowball_session, level_out, play_loop_smooth, row, set_turning, snowball_interrupt,
    sync_roll_animation, update_snowball_session,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use bt_render::animation::controller::PlaybackType;

/// How far above the floor the ball counts as about to land.
const LANDING_HEIGHT: i32 = 200;

/// The fall's exit (`func_8080056C_bssnowball`): pitch and roll go back to level.
#[doc(alias = "func_8080056C_bssnowball")]
pub fn fall_exit<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    level_out(world, player);
    leave_snowball_session(world, player);
}

/// The fall's enter (`func_808005A4_bssnowball`): the roll's animation looped, then held; the
/// modes and the turning.
#[doc(alias = "func_808005A4_bssnowball")]
pub fn fall_enter<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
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
}

/// The fall's update (`func_80800614_bssnowball`; declared `int` without a `return`: nothing):
/// the stick's speed, the roll animation, the landing; on the floor the ball stops sliding
/// and rolls on.
#[doc(alias = "func_80800614_bssnowball")]
pub fn fall_update<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_stick_speed(world, player, true);
    sync_roll_animation(world, player);
    if world.about_to_land(player, LANDING_HEIGHT) {
        // The original passes its `next_state` local, still 0.
        world.align_to_floor(player);
    }
    if world.player(player).is_stable() {
        world.settle_steps(player);
        world.player_mut(player).physics.set_target_speed(0.0);
        next = PlayerStateId::SNOWBALL_ROLL;
    }
    update_snowball_session(world, player);
    world.set_state(player, next);
}

/// The fall's row of the state table (`bssnowball_entrypoint_5`).
#[doc(alias = "bssnowball_entrypoint_5")]
pub fn fall_hook<W: SnowballBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fall_exit,
        fall_enter,
        fall_update,
        snowball_interrupt,
    )
}
