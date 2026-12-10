//! `actors::player::states::banjo::snooze_pack` (TU `bs/ban/snooze.c`): Banjo alone asleep in his
//! backpack (state class 20), regaining one health point a second: getting in (0x171), sleeping
//! (0x16F), crawling (0x170), getting out (0x172) and the pack's wrappers of the drone (0x60) and the
//! rest (0x61).
//!
//! The session of a state of the class: the first state to start it hides the pack, sets the
//! backpack's state to 6, pushes the stick's zones, sets the collision's size and forces the camera
//! ([`enter_snooze_pack_session`]); the last to leave undoes it ([`leave_snooze_pack_session`]).
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; every hook takes the world and the
//!   slot. The bound is [`SnoozePackBounds`]: the shack's ([`ShackSnoozeBounds`], with the narrow
//!   trait [`super::shack_pack::ShackSnoozeServices`] for both packs) plus the crawl's curve ([`SnoozePackServices`]).
//! - The scratch (the four words at +0x15C): byte 0 is the snore's phase ([`SnorePhase`]), byte 1
//!   "inside" (getting in). Step timer 0 is the heal's tick.
//! - The crawl's speed curve (`D_80800A60_bsbansnooze`, three points) is ROM content, read by the
//!   world behind [`SnoozePackServices::crawl_speed_scale`] (the plan's `SoloStateTables` is not on
//!   main; the wing whack's curve does the same). No value of it is written here.
//! - Twenty calls of the C have no argument (K&R: the session's two functions, the drone's, the
//!   rest's and `func_800951B4`): the register still holds the player (asm checked), so the port
//!   passes it (category D).
//! - Matching artefacts carry no behaviour and are not ported: the copy `arg | 0` of the session's
//!   functions, the empty `if` of getting in's exit, the copies of the animation's block pointer.
//! - The parameterless wrappers `func_8080037C` and `func_808004C0` (their only call is the
//!   session's leave) are [`leave_snooze_pack_session`] itself, which is a hook too.
//! - Sleeping at full health still changes the health by 0 (the original calls it).
//! - The state tables (`D_80800A40_bsbansnooze` to `D_80800AA8_bsbansnooze`) are the six getters
//!   `snooze_pack_*_hook`; no stop point.

use super::sack_pack::ids::{SLIDE, WATER};
use super::shack_pack::{
    ShackSnoozeBounds, play_loop_smooth, play_once_smooth, set_modes, stand_still, stick_out,
};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::states::kazooie::{
    hook_of, kazooie_drone_interrupt, kazooie_interrupt, released,
};
use crate::actors::player::{
    PlayerIntentId, PlayerSlot, PlayerStateId, StateClass, StateHook, StateScript, StepTimerId,
};
use bt_core::math::scalar::lerp;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The states the module sets and matches (the numbers are the original's).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// 0x16F: sleeping.
    pub const SNOOZE_PACK_SLEEP: PlayerStateId = PlayerStateId(0x16F);
    /// 0x170: crawling.
    pub const SNOOZE_PACK_CRAWL: PlayerStateId = PlayerStateId(0x170);
    /// 0x171: getting in.
    pub const SNOOZE_PACK_ENTER: PlayerStateId = PlayerStateId(0x171);
    /// 0x172: getting out.
    pub const SNOOZE_PACK_LEAVE: PlayerStateId = PlayerStateId(0x172);
}
use ids::{SNOOZE_PACK_CRAWL, SNOOZE_PACK_LEAVE, SNOOZE_PACK_SLEEP};

/// What the snooze pack's states ask of other owners' code besides [`ShackSnoozeBounds`]: one
/// method per original callee (the oracle stubs each at its address). A new narrow trait (note 12).
pub trait SnoozePackServices {
    /// `func_800F3780` over the crawl's speed curve (`D_80800A60_bsbansnooze`, a ROM table of the
    /// overlay: the concrete world names it, three points): the speed's scale at an animation time.
    fn crawl_speed_scale(&mut self, time: f32) -> f32;
}

/// The bound of the snooze pack's functions.
pub trait SnoozePackBounds: ShackSnoozeBounds + SnoozePackServices {}

impl<W> SnoozePackBounds for W where W: ShackSnoozeBounds + SnoozePackServices {}

/// The class of the snooze pack's states (the original's 0x14).
const SNOOZE_CLASS: StateClass = StateClass::SNOOZE_PACK;
/// Intent 1 (`bainput_enable`'s second argument): the one getting in switches off.
const ENTER_INTENT: PlayerIntentId = PlayerIntentId(1);
/// Step timer 0: the heal's tick.
const HEAL_TIMER: StepTimerId = StepTimerId(0);
/// Scratch byte 0 (+0x15C): the snore's phase.
const PHASE: usize = 0;
/// Scratch byte 1 (+0x15D): inside.
const INSIDE: usize = 1;

/// T1. The snore's phases (byte 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnorePhase {
    /// 0: no snore.
    Silent = 0,
    /// 1: the first cycle (the snore comes at 0.1).
    First = 1,
    /// 2: the later cycles (the snore comes at 0.01).
    Cycling = 2,
}

/// The start of a snooze state (`func_80800098_bsbansnooze`): when the state before was not a snooze
/// state, the pack is hidden, the backpack goes to 6, the stick's zones are pushed and narrowed, the
/// collision's size is set (60 high, 30 wide) and the camera forced to mode 8.
#[doc(alias = "func_80800098_bsbansnooze")]
pub fn enter_snooze_pack_session<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if !world.player(player).state.previous_is(table, SNOOZE_CLASS) {
        world.set_pack_shown(player, 0);
        world.set_backpack_state(player, 6);
        let this = world.player_mut(player);
        this.stick.push_zones();
        this.stick.set_zone_max(0, 0.12);
        this.stick.set_zone_max(1, 1.0);
        world.set_collision_size(player, 60.0, 30.0);
        world.force_camera(player, 8);
    }
}

/// The end of a snooze state (`func_80800000_bsbansnooze`, and the wrappers `func_8080037C`,
/// `func_808004C0`, which only call it): when the next state is a snooze state the backpack stays
/// at 6; else the backpack goes to 1 (unless it is), the pack is shown, the collision's size is
/// reset, the stick's zones come back and the forced camera is cleared. A hook too.
#[doc(alias = "func_80800000_bsbansnooze")]
#[doc(alias = "func_8080037C_bsbansnooze")]
#[doc(alias = "func_808004C0_bsbansnooze")]
pub fn leave_snooze_pack_session<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world.player(player).state.next_is(table, SNOOZE_CLASS) {
        if world.backpack_state(player) != 6 {
            world.set_backpack_state(player, 6);
        }
    } else {
        if world.backpack_state(player) != 1 {
            world.set_backpack_state(player, 1);
        }
        world.set_pack_shown(player, 1);
        world.reset_collision_size(player);
        world.player_mut(player).stick.pop_zones();
        world.clear_forced_camera(player);
    }
}

/// The speed the stick asks (`func_80800128_bsbansnooze`): none in the dead zone, else the stick's
/// place in its zone between 50 and 100, times `scale`.
#[doc(alias = "func_80800128_bsbansnooze")]
pub fn snooze_walk_speed<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot, scale: f32) {
    let this = world.player_mut(player);
    let position = this.stick.zone_position();
    if this.stick.zone() == StickZone::Dead {
        this.physics.set_target_speed(0.0);
    } else {
        this.physics
            .set_target_speed(lerp(position, 50.0, 100.0) * scale);
    }
}

/// Getting in's exit hook (`func_8080019C_bsbansnooze`): inside, the session's end; else the pack is
/// shown and the backpack goes to 1 (unless it is).
#[doc(alias = "func_8080019C_bsbansnooze")]
pub fn snooze_pack_enter_exit<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).scratch.byte(INSIDE) != 0 {
        leave_snooze_pack_session(world, player);
    } else if world.backpack_state(player) != 1 {
        world.set_pack_shown(player, 1);
        world.set_backpack_state(player, 1);
    }
}

/// Getting in's enter hook (`func_808001FC_bsbansnooze`): not inside yet, the animation, the modes,
/// the walk stopped, a voice, and intent 1 off.
#[doc(alias = "func_808001FC_bsbansnooze")]
pub fn snooze_pack_enter_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.set_byte(INSIDE, 0);
    play_once_smooth(world, player, 0x276, 1.5);
    set_modes(world, player, (1, 1, 3, 2));
    stand_still(world, player);
    world.play_voice(player, 0x583, 1.0);
    world.enable_intent(player, ENTER_INTENT, false);
}

/// Getting in's update hook (`func_80800278_bsbansnooze`): intent 1 on; the sounds at 0.18 and 0.22;
/// the pack hidden and the backpack at 2 at 0.1184; inside, with the session started, at 0.3703; the
/// sleep when the animation stops.
#[doc(alias = "func_80800278_bsbansnooze")]
pub fn snooze_pack_enter_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.enable_intent(player, ENTER_INTENT, true);
    if world.player(player).animation.is_at(0.18) {
        world.play_effect(player, 0x58C, 1.0);
    }
    if world.player(player).animation.is_at(0.22) {
        world.play_sound(player, 0x3FF, 1.0, 0x55F0);
    }
    if world.player(player).animation.is_at(0.1184) {
        world.set_pack_shown(player, 0);
        world.set_backpack_state(player, 2);
    }
    if world.player(player).animation.is_at(0.3703) {
        world.player_mut(player).scratch.set_byte(INSIDE, 1);
        enter_snooze_pack_session(world, player);
    }
    if world.player(player).animation.is_stopped() {
        next = SNOOZE_PACK_SLEEP;
    }
    world.set_state(player, next);
}

/// Getting in's table (`D_80800A40_bsbansnooze`, `bsbansnooze_entrypoint_0`).
#[doc(alias = "bsbansnooze_entrypoint_0")]
#[must_use]
pub fn snooze_pack_enter_hook<W: SnoozePackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        snooze_pack_enter_exit::<W>,
        snooze_pack_enter_enter::<W>,
        snooze_pack_enter_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// Getting out's enter hook (`func_8080039C_bsbansnooze`): the session, the animation, the modes,
/// the walk stopped and a sound.
#[doc(alias = "func_8080039C_bsbansnooze")]
pub fn snooze_pack_leave_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_snooze_pack_session(world, player);
    play_once_smooth(world, player, 0x279, 1.6);
    set_modes(world, player, (1, 1, 3, 2));
    stand_still(world, player);
    world.play_effect_with_volume(player, 0x58D, 1.0, 0x7530);
}

/// Getting out's update hook (`func_80800414_bsbansnooze`): a voice at 0.77, the pack shown with the
/// backpack at 1 at 0.6556, and state 1 when the animation stops.
#[doc(alias = "func_80800414_bsbansnooze")]
pub fn snooze_pack_leave_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.77) {
        world.play_voice(player, 0x584, 1.1);
    }
    if world.player(player).animation.is_at(0.6556) {
        world.set_backpack_state(player, 1);
        world.set_pack_shown(player, 1);
    }
    if world.player(player).animation.is_stopped() {
        next = SLIDE;
    }
    world.set_state(player, next);
}

/// Getting out's table (`D_80800A50_bsbansnooze`, `bsbansnooze_entrypoint_1`).
#[doc(alias = "bsbansnooze_entrypoint_1")]
#[must_use]
pub fn snooze_pack_leave_hook<W: SnoozePackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        leave_snooze_pack_session::<W>,
        snooze_pack_leave_enter::<W>,
        snooze_pack_leave_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The crawl's enter hook (`func_808004E0_bsbansnooze`): the session, the crawl loop, the modes, the
/// yaw's bounded speed, the duration and speed ranges and the duration scale 1.
#[doc(alias = "func_808004E0_bsbansnooze")]
pub fn snooze_pack_crawl_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_snooze_pack_session(world, player);
    play_loop_smooth(world, player, 0x278, 0.7);
    set_modes(world, player, (2, 3, 8, 14));
    let this = world.player_mut(player);
    this.yaw.set_bounded_speed(100.0, 3.5);
    this.animation.set_duration_range(0.1, 5.0);
    this.animation.set_speed_range(50.0, 100.0, 0.7, 0.7);
    this.animation.set_duration_scale(1.0);
}

/// The crawl's update hook (`func_80800588_bsbansnooze`): the stick's speed scaled by the curve at
/// the animation's time; the sleep when the stick rests and the player has almost stopped; getting
/// out when Z is let go; the water.
#[doc(alias = "func_80800588_bsbansnooze")]
pub fn snooze_pack_crawl_update<W: SnoozePackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let time = world
        .player(player)
        .animation
        .controller()
        .animation_timer();
    let scale = world.crawl_speed_scale(time);
    snooze_walk_speed(world, player, scale);
    if !stick_out(world, player) && world.player(player).physics.slower_than(3.0) {
        next = SNOOZE_PACK_SLEEP;
    }
    if released(world, player, ControllerButton::Z) {
        next = SNOOZE_PACK_LEAVE;
    }
    if world.in_water(player) {
        next = WATER;
    }
    world.set_state(player, next);
}

/// The crawl's table (`D_80800A78_bsbansnooze`, `bsbansnooze_entrypoint_2`).
#[doc(alias = "bsbansnooze_entrypoint_2")]
#[must_use]
pub fn snooze_pack_crawl_hook<W: SnoozePackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        leave_snooze_pack_session::<W>,
        snooze_pack_crawl_enter::<W>,
        snooze_pack_crawl_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The drone wrapper's exit hook (`func_8080064C_bsbansnooze`): the drone's exit, the session's end.
#[doc(alias = "func_8080064C_bsbansnooze")]
pub fn snooze_pack_drone_exit<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_snooze_pack_session(world, player);
}

/// The drone wrapper's enter hook (`func_80800674_bsbansnooze`): the session, the drone's enter.
#[doc(alias = "func_80800674_bsbansnooze")]
pub fn snooze_pack_drone_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_snooze_pack_session(world, player);
    world.drone_enter(player);
}

/// The drone wrapper's update hook (`func_8080069C_bsbansnooze`): the drone's update.
#[doc(alias = "func_8080069C_bsbansnooze")]
pub fn snooze_pack_drone_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}

/// The drone wrapper's table (`D_80800A88_bsbansnooze`, `bsbansnooze_entrypoint_3`).
#[doc(alias = "bsbansnooze_entrypoint_3")]
#[must_use]
pub fn snooze_pack_drone_hook<W: SnoozePackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        snooze_pack_drone_exit::<W>,
        snooze_pack_drone_enter::<W>,
        snooze_pack_drone_update::<W>,
        kazooie_drone_interrupt::<W>,
    )
}

/// The rest wrapper's exit hook (`func_808006D0_bsbansnooze`): the rest's end, the session's end.
#[doc(alias = "func_808006D0_bsbansnooze")]
pub fn snooze_pack_rest_exit<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_snooze_pack_session(world, player);
}

/// The rest wrapper's enter hook (`func_808006F8_bsbansnooze`): the session, the rest's start.
#[doc(alias = "func_808006F8_bsbansnooze")]
pub fn snooze_pack_rest_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_snooze_pack_session(world, player);
    world.enter_rest(player);
}

/// The rest wrapper's update hook (`func_80800720_bsbansnooze`): the sleep when the rest is over.
#[doc(alias = "func_80800720_bsbansnooze")]
pub fn snooze_pack_rest_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let next = if world.update_rest(player) {
        SNOOZE_PACK_SLEEP
    } else {
        PlayerStateId::NONE
    };
    world.set_state(player, next);
}

/// The rest wrapper's table (`D_80800A98_bsbansnooze`, `bsbansnooze_entrypoint_4`).
#[doc(alias = "bsbansnooze_entrypoint_4")]
#[must_use]
pub fn snooze_pack_rest_hook<W: SnoozePackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        snooze_pack_rest_exit::<W>,
        snooze_pack_rest_enter::<W>,
        snooze_pack_rest_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The sleep's exit hook (`func_8080076C_bsbansnooze`): the eyes open, the session's end.
#[doc(alias = "func_8080076C_bsbansnooze")]
pub fn snooze_pack_sleep_exit<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    world.open_eyes(player);
    leave_snooze_pack_session(world, player);
}

/// The sleep's enter hook (`func_80800794_bsbansnooze`): the session, the sleep animation looped,
/// the modes, the yaw's bounded speed, the walk stopped, the eyes closed, the heal's timer at 1 s,
/// a health change by 0 at full health, and the snore's phase: the first cycle unless the player
/// comes from the crawl.
#[doc(alias = "func_80800794_bsbansnooze")]
pub fn snooze_pack_sleep_enter<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    enter_snooze_pack_session(world, player);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(0x277);
    controller.set_duration(2.0);
    controller.set_transition_duration(0.6);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    set_modes(world, player, (1, 3, 8, 14));
    world.player_mut(player).yaw.set_bounded_speed(100.0, 3.5);
    stand_still(world, player);
    world.close_eyes(player);
    world.player_mut(player).step_timers.set(HEAL_TIMER, 1.0);
    let health = world.health(player);
    if world.max_health(player) == health {
        world.change_health(player, 0);
    }
    let phase = if world.player(player).state.previous() == SNOOZE_PACK_CRAWL {
        SnorePhase::Silent
    } else {
        SnorePhase::First
    };
    world
        .player_mut(player)
        .scratch
        .set_byte(PHASE, phase as u8);
}

/// The sleep's update hook (`func_808008A4_bsbansnooze`): once a second one health point up to the
/// most, with the jingle; the snore at 0.1 (the first cycle) or 0.01 and the breath at 0.5; the
/// later cycles from 0.99; getting out when Z is let go; the water.
#[doc(alias = "func_808008A4_bsbansnooze")]
pub fn snooze_pack_sleep_update<W: ShackSnoozeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let delta = world.frame_delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(HEAL_TIMER, delta)
    {
        world.player_mut(player).step_timers.set(HEAL_TIMER, 1.0);
        let health = world.health(player);
        if health < world.max_health(player) {
            world.start_track(8);
            world.change_health(player, 1);
        }
    }
    let phase = world.player(player).scratch.byte(PHASE);
    if phase != SnorePhase::Silent as u8 {
        let snore_at = if phase == SnorePhase::First as u8 {
            0.1
        } else {
            0.01
        };
        if world.player(player).animation.is_at(snore_at) {
            world.play_voice_random(player, 0x441, (0.93, 1.08), (20000, 22000));
        }
        if world.player(player).animation.is_at(0.5) {
            world.play_effect_random(player, 0x442, (0.93, 1.08), (20000, 22000));
        }
    }
    if world.player(player).animation.is_at(0.99) {
        world
            .player_mut(player)
            .scratch
            .set_byte(PHASE, SnorePhase::Cycling as u8);
    }
    if released(world, player, ControllerButton::Z) {
        next = SNOOZE_PACK_LEAVE;
    }
    if world.in_water(player) {
        next = WATER;
    }
    world.set_state(player, next);
}

/// The sleep's table (`D_80800AA8_bsbansnooze`, `bsbansnooze_entrypoint_5`).
#[doc(alias = "bsbansnooze_entrypoint_5")]
#[must_use]
pub fn snooze_pack_sleep_hook<W: SnoozePackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        snooze_pack_sleep_exit::<W>,
        snooze_pack_sleep_enter::<W>,
        snooze_pack_sleep_update::<W>,
        kazooie_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
