//! The washing machine's drone (`bs/washer.c`, state 0x5D): the first person's aim with the
//! laundry shot on Z.

use super::{
    SHOT_BUTTON, SHOT_COOLDOWN, SHOT_SOUND, SHOT_VOICE, SHOT_VOLUME, WasherBounds,
    enter_washer_session, leave_washer_session, row, update_washer_session,
};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::{DroneMode, PlayerSlot, StateHook, StateScript};
use crate::actors::transformations::detonator::states::{DetonatorStates, drone_interrupt_hook};
use crate::actors::transformations::washing_machine::component::shoot_laundry;

/// The seconds between two shots.
const SHOT_INTERVAL: f32 = 0.5;

/// Whether the drone runs its first-person mode (`_badrone_entrypoint_3(player) == 2`).
fn looks<W: WasherBounds>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).drone.mode() == DroneMode::LOOK
}

/// The drone's exit (`func_80800714_bswasher`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_80800714_bswasher")]
pub fn drone_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    if looks(world, player) {
        let block = world.player_mut(player);
        block.first_person.set_eggs_blocked(0);
        block
            .egg_selection
            .set_option(EggOptions::NO_COUNT_POPUP, false);
    }
    leave_washer_session(world, player);
    DetonatorStates::drone_exit(world, player);
}

/// The drone's enter (`func_80800770_bswasher`): the shot's timer is cleared; in the first-person
/// mode the eggs are blocked.
#[doc(alias = "func_80800770_bswasher")]
pub fn drone_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    DetonatorStates::drone_enter(world, player);
    world.player_mut(player).step_timers.set(SHOT_COOLDOWN, 0.0);
    if looks(world, player) {
        let block = world.player_mut(player);
        block
            .egg_selection
            .set_option(EggOptions::NO_COUNT_POPUP, true);
        block.first_person.set_eggs_blocked(1);
    }
}

/// The drone's update (`func_808007DC_bswasher`; declared `int` without a `return`: nothing): in
/// the first-person mode Z shoots the laundry when the cooldown has run out.
#[doc(alias = "func_808007DC_bswasher")]
pub fn drone_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_update(world, player);
    update_washer_session(world, player);
    if looks(world, player) {
        let frame_time = world.frame_time().delta();
        world
            .player_mut(player)
            .step_timers
            .count_down(SHOT_COOLDOWN, frame_time);
        if world.button_pressed(player, SHOT_BUTTON)
            && world.player(player).step_timers.is_zero(SHOT_COOLDOWN)
        {
            world.play_sound_random_pitch(player, SHOT_SOUND, 1.05, 1.15, SHOT_VOLUME);
            world.play_sound_random_pitch(player, SHOT_VOICE, 0.85, 0.95, SHOT_VOLUME);
            shoot_laundry(world, player);
            world
                .player_mut(player)
                .step_timers
                .set(SHOT_COOLDOWN, SHOT_INTERVAL);
        }
    }
}

/// The drone's row of the state table (`bswasher_entrypoint_2`).
#[doc(alias = "bswasher_entrypoint_2")]
pub fn drone_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_interrupt_hook,
    )
}
