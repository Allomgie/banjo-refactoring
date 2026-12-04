//! `actors::transformations::mumbo::states::fall` (TU `bs/mum.c`): Mumbo's fall (0xE9): the
//! animation loops, the phase 1 starts when the ground is near, a hard fall turns into a somersault
//! and the landing plays its animation once.
//!
//! The fall's phase is the scratch word +0x15C; the original's `switch` has no `default`, so a
//! word beyond 0 and 1 runs no arm.

use super::common::{
    MumboBounds, apply_mumbo_stick_speed, enter_mumbo_session, leave_mumbo_session,
    mumbo_interrupt, row,
};
use crate::actors::player::input::conditions::will_take_fall_damage;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};

/// The fall's animations and their durations: the loop, then the landing.
const FALL_ANIMATION: (i32, f32) = (0xBB, 0.6);
const LANDING_ANIMATION: (i32, f32, f32) = (0xBD, 0.5, 0.65);
/// The flag that holds the player still while it is set.
const HOLD_FLAG: PlayerFlagId = PlayerFlagId(0xF);
/// How near the ground the landing's animation starts.
const LANDING_HEIGHT: i32 = 0x5A;
/// The fall's phases.
const FALLING: u32 = 0;
const LANDING: u32 = 1;

/// The fall's exit (`func_808005E4_bsmum`).
#[doc(alias = "func_808005E4_bsmum")]
pub fn fall_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    leave_mumbo_session(world, player);
}

/// The fall's enter (`func_80800604_bsmum`): the session, the animation as a loop, the modes and
/// the phase 0.
#[doc(alias = "func_80800604_bsmum")]
pub fn fall_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        FALL_ANIMATION.0,
        FALL_ANIMATION.1,
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    world.player_mut(player).scratch.words[0] = FALLING;
}

/// The fall's update (`func_8080065C_bsmum`): the steering (still while the flag holds), the
/// landing's phase near the ground; without the flag a hard fall is a somersault and the water
/// the swim's entry, with it the water ends the jiggy dance; on the ground the footsteps refresh
/// and the landing plays.
#[doc(alias = "func_8080065C_bsmum")]
pub fn fall_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).flags.get(HOLD_FLAG) != 0 {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_mumbo_stick_speed(world, player);
    }
    if world.player(player).scratch.words[0] == FALLING
        && world.about_to_land(player, LANDING_HEIGHT)
    {
        world.player_mut(player).scratch.words[0] = LANDING;
    }
    if world.player(player).flags.is_clear(HOLD_FLAG) {
        if will_take_fall_damage(world, player) {
            next = PlayerStateId::MUMBO_SOMERSAULT;
        }
        if world.player(player).in_water() != 0 {
            next = PlayerStateId::MUMBO_SWIM_ENTRY;
        }
    } else if world.player(player).in_water() != 0 {
        world.cancel_held_jiggy_dance(player);
    }
    if world.player(player).is_stable() {
        world.refresh_footsteps(player);
        let settings = *world.animation_settings();
        world.player_mut(player).animation.play_once_smooth_from(
            &settings,
            LANDING_ANIMATION.0,
            LANDING_ANIMATION.1,
            LANDING_ANIMATION.2,
        );
        next = PlayerStateId::MUMBO_LAND;
    }
    world.set_state(player, next);
}

/// The fall's row of the state table (`bsmum_entrypoint_5`).
#[doc(alias = "bsmum_entrypoint_5")]
#[doc(alias = "_bsmum_entrypoint_5")]
pub fn fall_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, fall_exit, fall_enter, fall_update, mumbo_interrupt)
}
