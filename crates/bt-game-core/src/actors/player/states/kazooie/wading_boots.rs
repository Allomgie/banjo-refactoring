//! `actors::player::states::kazooie::wading_boots` (TU `bs/kaz/stilt.c`, overlay `bskazstilt`):
//! Kazooie alone in the wading boots (plan `4d/s3/kazooie_wading_boots.md`). Eight states: the
//! put-on (0x47), the idle (0x48), the walk (0x49), the jump (0x4A), the take-off (0x4B), the slide
//! (0x4D), the rest (0x4E) and the drone (0x5C).
//!
//! The states share Kazooie's boots session (state class 8, [`StateClass::WADING_BOOTS`]): when the
//! state before (after) is not of the class, [`kazooie_enter_session`] ([`kazooie_leave_session`])
//! makes Kazooie's state ([`enter_kazooie_state`]), saves the hit spheres and sets the second
//! sphere's bone, radius and height, pushes the stick's zones, sets the poses, the pitch's and the
//! roll's rates and the alarm (and puts them back). State timer 2 runs the shoes out as in Banjo's
//! boots: the alarm ticks ([`tick_alarm`]), the take-off follows when it is done, the plunge when the
//! player reaches water.
//!
//! The water test, the footstep, the walk speed, the alarm's tick and the rest's update are the
//! same code as Banjo's (`states::wading_boots`, one function with both aliases); so are the frames
//! of the idle, the walk, the jump, the slide and the drone, which take a [`WadingBootsProfile`]:
//! Kazooie's is [`KAZOOIE`].
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; a hook takes the world and the
//!   slot. The state table's four hooks are the eight getters `kazooie_*_hook`; every row answers
//!   an interrupt with the default answer (`func_80099B94`) except the drone's (`_bsdrone_entrypoint_3`).
//! - The calls without an argument in the K&R definitions find the player in the argument
//!   register: the port passes it (category D of the plan).
//! - The collision's second sphere is set directly (`func_8009E4AC` save, `func_8009E5A4` bone,
//!   `func_8009E55C` radius, `func_8009E53C` height; `func_8009E474` restore).
//! - The put-on and the take-off hold a sound source in the scratch byte of Banjo's boots
//!   ([`boots_sound`]); the take-off's animation is played backwards.

use super::{KazooieServices, hook_of, leave_kazooie_state};
use crate::actors::player::states::kazooie::{enter_kazooie_state, ids as kazooie_ids};
use crate::actors::player::states::rest::{RestBounds, enter_rest, leave_rest};
use crate::actors::player::states::wading_boots::{
    PUT_ON, TAKE_OFF, WadingBootsBounds, WadingBootsProfile, WadingBootsSlideTest,
    answer_interrupt_hook, begin_jump, begin_slide, boots_sound, drone_interrupt, drone_step,
    idle_step, in_water, jump_step, open_boots_sound, rest_update, slide_step, tick_alarm,
    walk_step,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayerStateTimerId, StateClass, StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_render::animation::controller::{Direction, PlaybackType};

/// The states the module sets, hands over to or names (the numbers are the original's).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// 0x48: the idle.
    pub const KAZOOIE_WADING_BOOTS_IDLE: PlayerStateId = PlayerStateId(0x48);
    /// 0x49: the walk.
    pub const KAZOOIE_WADING_BOOTS_WALK: PlayerStateId = PlayerStateId(0x49);
    /// 0x4A: the jump.
    pub const KAZOOIE_WADING_BOOTS_JUMP: PlayerStateId = PlayerStateId(0x4A);
    /// 0x4B: the take-off.
    pub const KAZOOIE_WADING_BOOTS_TAKE_OFF: PlayerStateId = PlayerStateId(0x4B);
    /// 0x4D: the slide.
    pub const KAZOOIE_WADING_BOOTS_SLIDE: PlayerStateId = PlayerStateId(0x4D);
    /// 0x4E: the rest.
    pub const KAZOOIE_WADING_BOOTS_REST: PlayerStateId = PlayerStateId(0x4E);
    /// 0x5C: the drone.
    pub const KAZOOIE_WADING_BOOTS_DRONE: PlayerStateId = PlayerStateId(0x5C);
}

use ids::{
    KAZOOIE_WADING_BOOTS_IDLE, KAZOOIE_WADING_BOOTS_JUMP, KAZOOIE_WADING_BOOTS_SLIDE,
    KAZOOIE_WADING_BOOTS_TAKE_OFF, KAZOOIE_WADING_BOOTS_WALK,
};

/// Kazooie's profile in the shared frames (the numbers are the original's).
pub const KAZOOIE: WadingBootsProfile = WadingBootsProfile {
    idle: KAZOOIE_WADING_BOOTS_IDLE,
    walk: KAZOOIE_WADING_BOOTS_WALK,
    jump: KAZOOIE_WADING_BOOTS_JUMP,
    take_off: KAZOOIE_WADING_BOOTS_TAKE_OFF,
    slide: KAZOOIE_WADING_BOOTS_SLIDE,
    in_water: kazooie_ids::FALL_INTO_WATER,
    jump_animation: 0x14A,
    slide_test: WadingBootsSlideTest::SlidingOnSteep,
};

/// State timer 2: the boots' time.
const BOOTS_TIMER: PlayerStateTimerId = PlayerStateTimerId::WADING_BOOTS;
/// Step timer 4, counted up at the session's exit.
const EXIT_TIMER: StepTimerId = StepTimerId(4);
/// Flag 0xE: the player touches the boots' pad.
const TOUCHING_BOOTS: PlayerFlagId = PlayerFlagId::TOUCHING_WADING_BOOTS;
/// The put-on's and the take-off's animation.
const PUT_ON_ANIMATION: i16 = 0x27F;
/// The idle's animation.
const IDLE_ANIMATION: i32 = 0x149;
/// The walk's animation.
const WALK_ANIMATION: i32 = 0x280;
/// The collision's sphere the session sets, its bone, radius and height.
const BOOTS_SPHERE: usize = 1;

/// The session's enter (`func_8080013C_bskazstilt`): unless the state before was of the class,
/// Kazooie's state, flag 0xE cleared, the second sphere saved and set, the stick's zones pushed
/// and limited, the poses, the rates and the alarm.
#[doc(alias = "func_8080013C_bskazstilt")]
pub fn kazooie_enter_session<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .previous_is(table, StateClass::WADING_BOOTS)
    {
        return;
    }
    enter_kazooie_state(world, player);
    let block = world.player_mut(player);
    block.flags.clear(TOUCHING_BOOTS);
    block.hit_spheres.save();
    block.hit_spheres.set_bone(BOOTS_SPHERE, 1);
    block.hit_spheres.set_radius(BOOTS_SPHERE, 40.0);
    block.hit_spheres.set_height(BOOTS_SPHERE, -50.0);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.03);
    block.stick.set_zone_max(1, 1.0);
    world.set_expression(player, 1);
    world.set_leg_pose(player, 1);
    world.set_long_legs(player, 1);
    let block = world.player_mut(player);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    world.new_alarm(player);
}

/// The session's exit (`func_80800234_bskazstilt`): unless the state after is of the class, the
/// alarm is freed, the spheres and the stick's zones put back, the poses, the ideal angles, timer 2
/// and the music's zone put back; step timer 4 counts up, the alarm ticks, Kazooie's state is left.
#[doc(alias = "func_80800234_bskazstilt")]
pub fn kazooie_leave_session<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .next_is(table, StateClass::WADING_BOOTS)
    {
        return;
    }
    world.free_alarm(player);
    let block = world.player_mut(player);
    block.hit_spheres.restore();
    block.stick.pop_zones();
    world.set_expression(player, 0);
    world.set_leg_pose(player, 0);
    world.set_long_legs(player, 0);
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.state_timers.clear(BOOTS_TIMER);
    world.set_music_zone(1);
    world
        .player_mut(player)
        .step_timers
        .count_up(EXIT_TIMER, 0.5);
    tick_alarm(world, player);
    leave_kazooie_state(world, player);
}

/// The put-on's enter (`bskazstilt_entrypoint_0`): the session's enter, the animation once, the
/// modes, no speed, the boots' time, the music's zone 2, the source's sound, and the source plays.
#[doc(alias = "bskazstilt_entrypoint_0")]
#[doc(alias = "_bskazstilt_entrypoint_0")]
pub fn kazooie_put_on_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    kazooie_enter_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, i32::from(PUT_ON_ANIMATION), 1.0);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    let time = world.boots_time(player);
    world.player_mut(player).state_timers.set(BOOTS_TIMER, time);
    world.set_music_zone(2);
    open_boots_sound(world, player, &PUT_ON);
    let source = boots_sound(&world.player(player).scratch);
    world.play_source(source);
}

/// The put-on's update (`bskazstilt_entrypoint_1`): the alarm, the floor alignment; the idle when
/// the animation stopped.
#[doc(alias = "bskazstilt_entrypoint_1")]
#[doc(alias = "_bskazstilt_entrypoint_1")]
pub fn kazooie_put_on_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    tick_alarm(world, player);
    KazooieServices::align_to_floor_scaled(world, player, true, 0.5);
    if world.player(player).animation.controller().is_stopped() {
        next = KAZOOIE_WADING_BOOTS_IDLE;
    }
    KazooieServices::set_state(world, player, next);
}

/// The put-on's exit (`bskazstilt_entrypoint_2`): the session's exit, then the source is finished.
#[doc(alias = "bskazstilt_entrypoint_2")]
#[doc(alias = "_bskazstilt_entrypoint_2")]
pub fn kazooie_put_on_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    kazooie_leave_session(world, player);
    let source = boots_sound(&world.player(player).scratch);
    world.finish_source(source);
}

/// The idle's enter (`bskazstilt_entrypoint_4`): the animation loops, the modes, no speed, the
/// session's enter.
#[doc(alias = "bskazstilt_entrypoint_4")]
#[doc(alias = "_bskazstilt_entrypoint_4")]
pub fn kazooie_idle_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, IDLE_ANIMATION, 1.0);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    kazooie_enter_session(world, player);
}

/// The idle's update (`bskazstilt_entrypoint_5`).
#[doc(alias = "bskazstilt_entrypoint_5")]
#[doc(alias = "_bskazstilt_entrypoint_5")]
pub fn kazooie_idle_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    idle_step(world, player, &KAZOOIE);
}

/// The exit of the idle, the walk and the slide (`bskazstilt_entrypoint_6`, `_10`, `_22`): the
/// session's exit.
#[doc(alias = "bskazstilt_entrypoint_6")]
#[doc(alias = "_bskazstilt_entrypoint_6")]
#[doc(alias = "bskazstilt_entrypoint_10")]
#[doc(alias = "_bskazstilt_entrypoint_10")]
#[doc(alias = "bskazstilt_entrypoint_22")]
#[doc(alias = "_bskazstilt_entrypoint_22")]
pub fn kazooie_boots_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    kazooie_leave_session(world, player);
}

/// The walk's enter (`bskazstilt_entrypoint_8`): the animation loops, the modes, the animation's
/// speed range.
#[doc(alias = "bskazstilt_entrypoint_8")]
#[doc(alias = "_bskazstilt_entrypoint_8")]
pub fn kazooie_walk_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, WALK_ANIMATION, 1.0);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world
        .player_mut(player)
        .animation
        .set_speed_range(80.0, 500.0, 1.0, 0.8);
}

/// The walk's update (`bskazstilt_entrypoint_9`).
#[doc(alias = "bskazstilt_entrypoint_9")]
#[doc(alias = "_bskazstilt_entrypoint_9")]
pub fn kazooie_walk_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    walk_step(world, player, &KAZOOIE);
}

/// The take-off's enter (`bskazstilt_entrypoint_12`): the animation backwards, the modes, no speed,
/// the source's sound.
#[doc(alias = "bskazstilt_entrypoint_12")]
#[doc(alias = "_bskazstilt_entrypoint_12")]
pub fn kazooie_take_off_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_direction(Direction::Backward);
    controller.set_animation_index(PUT_ON_ANIMATION);
    controller.set_duration(0.4);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    open_boots_sound(world, player, &TAKE_OFF);
}

/// The take-off's update (`bskazstilt_entrypoint_13`): the alignment, the source plays at its
/// point, the idle of Kazooie alone when the animation stopped, the plunge in water.
#[doc(alias = "bskazstilt_entrypoint_13")]
#[doc(alias = "_bskazstilt_entrypoint_13")]
pub fn kazooie_take_off_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player, true);
    if world.player(player).animation.controller().has_passed(0.68) {
        let source = boots_sound(&world.player(player).scratch);
        world.play_source(source);
    }
    if world.player(player).animation.controller().is_stopped() {
        next = kazooie_ids::KAZOOIE_IDLE;
    }
    if in_water(world, player) {
        next = KAZOOIE.in_water;
    }
    KazooieServices::set_state(world, player, next);
}

/// The take-off's exit (`bskazstilt_entrypoint_14`): the source is finished, then the session's
/// exit.
#[doc(alias = "bskazstilt_entrypoint_14")]
#[doc(alias = "_bskazstilt_entrypoint_14")]
pub fn kazooie_take_off_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    let source = boots_sound(&world.player(player).scratch);
    world.finish_source(source);
    kazooie_leave_session(world, player);
}

/// The jump's enter (`bskazstilt_entrypoint_16`).
#[doc(alias = "bskazstilt_entrypoint_16")]
#[doc(alias = "_bskazstilt_entrypoint_16")]
pub fn kazooie_jump_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    begin_jump(world, player, &KAZOOIE);
}

/// The jump's update (`bskazstilt_entrypoint_17`).
#[doc(alias = "bskazstilt_entrypoint_17")]
#[doc(alias = "_bskazstilt_entrypoint_17")]
pub fn kazooie_jump_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    jump_step(world, player, &KAZOOIE);
}

/// The jump's exit (`bskazstilt_entrypoint_18`): the gravity back, the session's exit.
#[doc(alias = "bskazstilt_entrypoint_18")]
#[doc(alias = "_bskazstilt_entrypoint_18")]
pub fn kazooie_jump_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::reset_gravity(world, player);
    kazooie_leave_session(world, player);
}

/// The slide's enter (`bskazstilt_entrypoint_20`): the session's enter, then the slide's start.
#[doc(alias = "bskazstilt_entrypoint_20")]
#[doc(alias = "_bskazstilt_entrypoint_20")]
pub fn kazooie_slide_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    kazooie_enter_session(world, player);
    begin_slide(world, player, &KAZOOIE);
}

/// The slide's update (`bskazstilt_entrypoint_21`).
#[doc(alias = "bskazstilt_entrypoint_21")]
#[doc(alias = "_bskazstilt_entrypoint_21")]
pub fn kazooie_slide_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    slide_step(world, player, &KAZOOIE);
}

/// The rest's exit (`bskazstilt_entrypoint_24`): the rest's end, then the session's exit.
#[doc(alias = "bskazstilt_entrypoint_24")]
#[doc(alias = "_bskazstilt_entrypoint_24")]
pub fn kazooie_rest_exit<W: WadingBootsBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    kazooie_leave_session(world, player);
}

/// The rest's enter (`bskazstilt_entrypoint_25`): the session's enter, then the rest's start.
#[doc(alias = "bskazstilt_entrypoint_25")]
#[doc(alias = "_bskazstilt_entrypoint_25")]
pub fn kazooie_rest_enter<W: WadingBootsBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    kazooie_enter_session(world, player);
    enter_rest(world, player);
}

/// The drone's enter (`bskazstilt_entrypoint_28`): the session's enter, then the drone's.
#[doc(alias = "bskazstilt_entrypoint_28")]
#[doc(alias = "_bskazstilt_entrypoint_28")]
pub fn kazooie_drone_enter<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    kazooie_enter_session(world, player);
    KazooieServices::drone_enter(world, player);
}

/// The drone's update (`bskazstilt_entrypoint_29`).
#[doc(alias = "bskazstilt_entrypoint_29")]
#[doc(alias = "_bskazstilt_entrypoint_29")]
pub fn kazooie_drone_update<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    drone_step(world, player, &KAZOOIE);
}

/// The drone's exit (`bskazstilt_entrypoint_30`): the drone's exit, then the session's.
#[doc(alias = "bskazstilt_entrypoint_30")]
#[doc(alias = "_bskazstilt_entrypoint_30")]
pub fn kazooie_drone_exit<W: WadingBootsBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_exit(world, player);
    kazooie_leave_session(world, player);
}

/// The put-on's row of the state table (`D_80801200_bskazstilt`, `bskazstilt_entrypoint_3`).
#[doc(alias = "bskazstilt_entrypoint_3")]
#[doc(alias = "_bskazstilt_entrypoint_3")]
#[must_use]
pub fn kazooie_put_on_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_put_on_exit::<W>,
        kazooie_put_on_enter::<W>,
        kazooie_put_on_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The idle's row (`D_80801210_bskazstilt`, `bskazstilt_entrypoint_7`).
#[doc(alias = "bskazstilt_entrypoint_7")]
#[doc(alias = "_bskazstilt_entrypoint_7")]
#[must_use]
pub fn kazooie_idle_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_boots_exit::<W>,
        kazooie_idle_enter::<W>,
        kazooie_idle_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The walk's row (`D_80801220_bskazstilt`, `bskazstilt_entrypoint_11`).
#[doc(alias = "bskazstilt_entrypoint_11")]
#[doc(alias = "_bskazstilt_entrypoint_11")]
#[must_use]
pub fn kazooie_walk_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_boots_exit::<W>,
        kazooie_walk_enter::<W>,
        kazooie_walk_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The take-off's row (`D_80801230_bskazstilt`, `bskazstilt_entrypoint_15`).
#[doc(alias = "bskazstilt_entrypoint_15")]
#[doc(alias = "_bskazstilt_entrypoint_15")]
#[must_use]
pub fn kazooie_take_off_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_take_off_exit::<W>,
        kazooie_take_off_enter::<W>,
        kazooie_take_off_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The jump's row (`D_80801240_bskazstilt`, `bskazstilt_entrypoint_19`).
#[doc(alias = "bskazstilt_entrypoint_19")]
#[doc(alias = "_bskazstilt_entrypoint_19")]
#[must_use]
pub fn kazooie_jump_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_jump_exit::<W>,
        kazooie_jump_enter::<W>,
        kazooie_jump_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The slide's row (`D_80801250_bskazstilt`, `bskazstilt_entrypoint_23`).
#[doc(alias = "bskazstilt_entrypoint_23")]
#[doc(alias = "_bskazstilt_entrypoint_23")]
#[must_use]
pub fn kazooie_slide_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_boots_exit::<W>,
        kazooie_slide_enter::<W>,
        kazooie_slide_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The rest's row (`D_80801260_bskazstilt`, `bskazstilt_entrypoint_27`); its update is Banjo's.
#[doc(alias = "bskazstilt_entrypoint_27")]
#[doc(alias = "_bskazstilt_entrypoint_27")]
#[must_use]
pub fn kazooie_rest_hook<W: WadingBootsBounds + RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_rest_exit::<W>,
        kazooie_rest_enter::<W>,
        rest_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The drone's row (`D_80801270_bskazstilt`, `bskazstilt_entrypoint_31`).
#[doc(alias = "bskazstilt_entrypoint_31")]
#[doc(alias = "_bskazstilt_entrypoint_31")]
#[must_use]
pub fn kazooie_drone_hook<W: WadingBootsBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_drone_exit::<W>,
        kazooie_drone_enter::<W>,
        kazooie_drone_update::<W>,
        drone_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
