//! The wait (`bsbswim_entrypoint_13`): the passive idle after the split-up, with an interrupt
//! filter.

use super::*;
use crate::actors::player::InterruptReply;
use scratch::{hold_split_up, set_hold_split_up};

/// The wait's interrupt hook (`func_80801ACC_bsbswim`): code 0x71 holds the split-up and is
/// accepted; a hit asks the pair to regroup unless held, then gets the default answer; every other
/// code the default answer.
#[doc(alias = "func_80801ACC_bsbswim")]
pub fn interrupt<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let code = world.player(player).state.interrupt();
    if code == ids::HOLD_SPLIT_UP {
        let this = world.player_mut(player);
        set_hold_split_up(&mut this.scratch, 1);
        this.state.set_reply(InterruptReply::ACCEPTED);
        return;
    }
    if matches!(
        code.0,
        0x1F | 0x20 | 0x21 | 0x24 | 0x2D | 0x2E | 0x31 | 0x33 | 0x4E | 0x51 | 0x52 | 0x68 | 0x6F
    ) {
        if hold_split_up(&world.player(player).scratch) == 0 {
            world.request_regroup(player);
            world.answer_interrupt(player);
        }
        return;
    }
    world.answer_interrupt(player);
}

/// The wait's enter hook (`func_80801B84_bsbswim`): not held, the tread's animation, the modes, no
/// velocity, no swim speed, the session, no first person, the breath's sounds off.
#[doc(alias = "func_80801B84_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    set_hold_split_up(&mut world.player_mut(player).scratch, 0);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, idle::TREAD_ANIMATION, 2.0);
    set_swim_modes(world, player);
    world.player_mut(player).physics.set_target_velocity(None);
    world.set_swim_speed(player, 0.0);
    world.player_mut(player).physics.set_velocity(None);
    enter_dive_session(world, player);
    world.swim_first_person(player, false);
    world.set_breath_sounds(player, 0);
}

/// The wait's update hook (`func_80801C04_bsbswim`): nothing.
#[doc(alias = "func_80801C04_bsbswim")]
pub fn update<W: DiveBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The wait's exit hook (`func_80801C0C_bsbswim`): the breath's sounds on, the first person's mode
/// back (keeping Banjo), the collision searched again, the session's end.
#[doc(alias = "func_80801C0C_bsbswim")]
pub fn exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.set_breath_sounds(player, 1);
    world.swim_first_person_with(player, true, 1);
    world.search_collision_again(player);
    leave_dive_session(world, player);
}

/// The wait's table (`D_80801F88_bsbswim`, `bsbswim_entrypoint_13`).
#[doc(alias = "bsbswim_entrypoint_13")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, exit::<W>, enter::<W>, update::<W>, interrupt::<W>)
}
