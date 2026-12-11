//! `actors::transformations::mumbo::states::swim` (TU `bs/mum/swim.c`, overlay `bsmumswim`): Mumbo
//! on the water's surface. Five states: the entry from above (0xF4), the idle (0xF0), the paddle
//! (0xF1), the rest (0xF2) and the drone (0xF3); plan `4d/s3/kazooie_swim.md`.
//!
//! Every state sets the water's physics up around itself ([`enter_water`], [`leave_water`]) and
//! lives in Mumbo's session (`enter_mumbo_session`, `leave_mumbo_session`; the session runs for
//! every hook, the water's physics only when the state before (after) is not one of the water's).
//!
//! The parts the TU copies from Kazooie's `bs/kaz/paddle.c` are written once, in
//! [`states::kazooie::swim`](crate::actors::player::states::kazooie::swim) (Q-4d-6): the paddle's
//! speed, the entry's exit, set-up and frame. They take what differs as parameters; Mumbo's states
//! call them and add the session.
//!
//! Deferred: `func_80800000_bsmumswim` (the breath bubble, 176 bytes) is the code of `swim`'s
//! second function (unit `s3/swim`, not on main yet): the idle's update reaches it through the
//! narrow trait [`MumboBreathServices`]; the unit that ports `swim` replaces the method by a direct
//! name.
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; a hook takes the world and the
//!   slot. The state table's four hooks are the five getters `*_hook`.
//! - The idle's and the paddle's, the rest's and the drone's interrupt is Mumbo's
//!   ([`mumbo_interrupt`], the table entry `_bsmum_entrypoint_0`); the drone's is the drone's own.
//! - The idle's update asks for the ripple and the breath bubble each with its own draw (two
//!   separate tests of the frame mask and of the random number).
//! - The entry's sink speed is the scratch float at +0x16C, as Kazooie's.

use super::common::{MumboBounds, enter_mumbo_session, leave_mumbo_session, mumbo_interrupt, row};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::kazooie::swim::{
    KazooieSwimServices, begin_entry, entry_exit, entry_step, set_paddle_speed,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    StateTraits, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The paddle's state (0xF1; the other states are `PlayerStateId`'s constants).
const MUMBO_SWIM_PADDLE: PlayerStateId = PlayerStateId(0xF1);

/// The animations of the states (the numbers are the original's asset indices).
const PADDLE_ANIMATION: i16 = 0x9C;
const IDLE_ANIMATION: i16 = 0x9D;
/// The entry's animation is the idle's.
const ENTRY_ANIMATION: i32 = IDLE_ANIMATION as i32;

/// The water's gravity and terminal velocity.
const WATER_GRAVITY: f32 = 100.0;
const WATER_TERMINAL_VELOCITY: f32 = 133.33;

/// The one call of the unit that is another unit's function: Mumbo's breath bubble.
pub trait MumboBreathServices {
    /// `func_80800000_bsmumswim` (unit `s3/swim`, not on main). Spawns a breath bubble at the
    /// mouth or the beak when the water was found.
    fn spawn_breath_bubble(&mut self, player: PlayerSlot);
}

/// The bound of the water's states of Mumbo.
pub trait MumboSwimBounds: MumboBounds + KazooieSwimServices + MumboBreathServices {}

impl<W> MumboSwimBounds for W where W: MumboBounds + KazooieSwimServices + MumboBreathServices {}

/// The water's exit (`func_80800198_bsmumswim`): unless the next state is one of the water's,
/// gravity and terminal velocity are put back, the collision mode and the stick's wide zones too;
/// Mumbo's session ends in every case.
#[doc(alias = "func_80800198_bsmumswim")]
pub fn leave_water<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if !world
        .player(player)
        .state
        .next_has(table, StateTraits::IN_WATER)
    {
        world.swim_reset_terminal_velocity(player);
        world.swim_reset_gravity(player);
        world.set_collision_mode(player, 1);
        world.player_mut(player).stick.set_three_zones_wide();
    }
    leave_mumbo_session(world, player);
}

/// The water's enter (`func_80800114_bsmumswim`): Mumbo's session; unless the state before was one
/// of the water's, gravity, terminal velocity, the stick's zones and the collision mode are set for
/// the surface.
#[doc(alias = "func_80800114_bsmumswim")]
pub fn enter_water<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .previous_has(table, StateTraits::IN_WATER)
    {
        return;
    }
    let block = world.player_mut(player);
    block.physics.set_gravity(WATER_GRAVITY);
    block.physics.set_terminal_velocity(WATER_TERMINAL_VELOCITY);
    block.stick.set_zone_max(0, 0.03);
    block.stick.set_zone_max(1, 1.0);
    world.set_collision_mode(player, 3);
}

/// The entry's exit (`bsmumswim_entrypoint_0`): the entry's exit, then Mumbo's session ends.
#[doc(alias = "bsmumswim_entrypoint_0")]
#[doc(alias = "_bsmumswim_entrypoint_0")]
pub fn entry_exit_hook<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    entry_exit(world, player);
    leave_mumbo_session(world, player);
}

/// The entry's enter (`bsmumswim_entrypoint_1`): Mumbo's session, then the entry's body with the
/// idle's animation.
#[doc(alias = "bsmumswim_entrypoint_1")]
#[doc(alias = "_bsmumswim_entrypoint_1")]
pub fn entry_enter<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    let settings = *world.animation_settings();
    begin_entry(world, player, ENTRY_ANIMATION, &settings);
}

/// The entry's update (`bsmumswim_entrypoint_2`): the entry's frame, on to the idle, or to Mumbo's
/// idle on land when out of the water.
#[doc(alias = "bsmumswim_entrypoint_2")]
#[doc(alias = "_bsmumswim_entrypoint_2")]
pub fn entry_update<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    entry_step(
        world,
        player,
        PlayerStateId::MUMBO_SWIM_IDLE,
        PlayerStateId::MUMBO_IDLE,
    );
}

/// The idle's enter (`func_80800498_bsmumswim`): the water; the animation restarts, blended in
/// slowly after the paddle, and loops; the modes, the bounded yaw, no speed, the camera forced to
/// mode 8.
#[doc(alias = "func_80800498_bsmumswim")]
pub fn idle_enter<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    let settings = *world.animation_settings();
    let after_paddle = world.player(player).state.previous() == MUMBO_SWIM_PADDLE;
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    if after_paddle {
        controller.set_transition_duration(0.8);
    }
    controller.set_animation_index(IDLE_ANIMATION);
    controller.set_duration(2.8);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(500.0, 5.0);
    block.physics.set_target_speed(0.0);
    world.force_camera(player, 8);
}

/// The idle's update (`func_8080056C_bsmumswim`): a ripple and a breath bubble, each on one frame
/// in eight with its own draw; Mumbo's voice at five points of the animation; then the paddle when
/// the stick leaves the centre, Mumbo's idle out of the water, the drone's look in the first
/// person, the jump on A while clamped (the last that holds wins).
#[doc(alias = "func_8080056C_bsmumswim")]
pub fn idle_update<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.swim_masked_frames(7) == 0 && world.swim_rng_mut().next_unit() < 0.5 {
        world.spawn_player_ripple(player, 1);
    }
    if world.swim_masked_frames(7) == 0 && world.swim_rng_mut().next_unit() < 0.5 {
        world.spawn_breath_bubble(player);
    }
    let at_voice_point = [0.01, 0.2, 0.4, 0.6, 0.8].into_iter().any(|point| {
        world
            .player(player)
            .animation
            .controller()
            .has_passed(point)
    });
    if at_voice_point {
        world.play_voice_random(player, 0x678, 0.85, 1.15, 18000, 18000);
    }
    if world.player(player).stick.zone() == StickZone::First {
        next = MUMBO_SWIM_PADDLE;
    }
    if !world.swim_in_water(player) {
        next = PlayerStateId::MUMBO_IDLE;
    }
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    if world.is_clamped(player) && world.button_pressed(player, ControllerButton::A) {
        next = PlayerStateId::MUMBO_JUMP;
    }
    world.set_state(player, next);
}

/// The idle's exit (`func_80800714_bsmumswim`): the water's exit, then the camera back.
#[doc(alias = "func_80800714_bsmumswim")]
pub fn idle_exit<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    leave_water(world, player);
    world.clear_forced_camera(player);
}

/// The paddle's enter (`func_80800750_bsmumswim`): the water; the animation restarts at 0.8 of its
/// length, blended in slowly after the idle and quickly otherwise, and loops; the speed ranges, the
/// bounded yaw, the turn and the physics.
#[doc(alias = "func_80800750_bsmumswim")]
pub fn paddle_enter<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    let blend = if world.player(player).state.previous() == PlayerStateId::MUMBO_SWIM_IDLE {
        0.8
    } else {
        0.2
    };
    enter_water(world, player);
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    controller.reset(&settings);
    controller.set_transition_duration(blend);
    controller.set_animation_index(PADDLE_ANIMATION);
    controller.set_start(0.8);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    block.animation.set_update_mode(PlayerAnimUpdateMode(2));
    block.animation.set_duration_range(0.3, 1.5);
    block.animation.set_speed_range(30.0, 350.0, 1.0, 0.5);
    block.yaw.set_update_mode(YawUpdateMode(3));
    block.yaw.set_bounded_speed(500.0, 5.0);
    block.turn_control.set_mode(TurnMode(1));
    world.swim_set_physics_mode(player, PlayerPhysicsMode(2));
}

/// The paddle's update (`func_80800870_bsmumswim`): the splashes at two points of the animation,
/// the stroke's sound at two others, the speed; then the idle when the stick is centred, Mumbo's
/// idle out of the water, the jump on A while clamped (the last that holds wins).
#[doc(alias = "func_80800870_bsmumswim")]
pub fn paddle_update<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let passed = |world: &mut W, point: f32| {
        world
            .player(player)
            .animation
            .controller()
            .has_passed(point)
    };
    if passed(world, 0.38) {
        world.spawn_player_splash(player, 1);
    }
    if passed(world, 0.88) {
        world.spawn_player_splash(player, 0);
    }
    if passed(world, 0.2) {
        world.play_voice_random_pitch(player, 0x40C, 0.9, 1.1);
    }
    if passed(world, 0.7) {
        world.play_voice_random_pitch(player, 0x40C, 0.9, 1.1);
    }
    set_paddle_speed(world, player);
    if world.player(player).stick.zone() == StickZone::Dead {
        next = PlayerStateId::MUMBO_SWIM_IDLE;
    }
    if !world.swim_in_water(player) {
        next = PlayerStateId::MUMBO_IDLE;
    }
    if world.is_clamped(player) && world.button_pressed(player, ControllerButton::A) {
        next = PlayerStateId::MUMBO_JUMP;
    }
    world.set_state(player, next);
}

/// The paddle's exit (`func_808009A0_bsmumswim`): the water's exit.
#[doc(alias = "func_808009A0_bsmumswim")]
pub fn paddle_exit<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    leave_water(world, player);
}

/// The rest's exit (`func_808009D4_bsmumswim`): the rest's end, then the water's exit.
#[doc(alias = "func_808009D4_bsmumswim")]
pub fn rest_exit<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_water(world, player);
}

/// The rest's enter (`func_808009FC_bsmumswim`): the water, then the rest's start.
#[doc(alias = "func_808009FC_bsmumswim")]
pub fn rest_enter<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    world.enter_rest(player);
}

/// The rest's update (`func_80800A24_bsmumswim`): Mumbo's swim idle when the rest is over.
#[doc(alias = "func_80800A24_bsmumswim")]
pub fn rest_update<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.update_rest(player) {
        next = PlayerStateId::MUMBO_SWIM_IDLE;
    }
    world.set_state(player, next);
}

/// The drone's enter (`func_80800A70_bsmumswim`): the water, then the drone's enter.
#[doc(alias = "func_80800A70_bsmumswim")]
pub fn drone_enter<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    world.drone_enter(player);
}

/// The drone's update (`func_80800A98_bsmumswim`): Mumbo's idle on land when the look reaches
/// land; the drone's frame runs either way.
#[doc(alias = "func_80800A98_bsmumswim")]
pub fn drone_update<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.looks_on_land(player) {
        next = PlayerStateId::MUMBO_IDLE;
    }
    world.drone_update(player);
    world.set_state(player, next);
}

/// The drone's exit (`func_80800ADC_bsmumswim`): the drone's exit, then the water's.
#[doc(alias = "func_80800ADC_bsmumswim")]
pub fn drone_exit<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_water(world, player);
}

/// The drone's interrupt (the table entry `_bsdrone_entrypoint_3`, s1/drone's stub).
pub fn drone_interrupt_hook<W: MumboSwimBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}

/// The entry's row of the state table (`D_80800B30_bsmumswim`, `bsmumswim_entrypoint_3`).
#[doc(alias = "bsmumswim_entrypoint_3")]
#[doc(alias = "_bsmumswim_entrypoint_3")]
pub fn entry_hook<W: MumboSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        entry_exit_hook,
        entry_enter,
        entry_update,
        mumbo_interrupt,
    )
}

/// The idle's row of the state table (`D_80800B40_bsmumswim`, `bsmumswim_entrypoint_4`).
#[doc(alias = "bsmumswim_entrypoint_4")]
#[doc(alias = "_bsmumswim_entrypoint_4")]
pub fn idle_hook<W: MumboSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, idle_exit, idle_enter, idle_update, mumbo_interrupt)
}

/// The paddle's row of the state table (`D_80800B50_bsmumswim`, `bsmumswim_entrypoint_5`).
#[doc(alias = "bsmumswim_entrypoint_5")]
#[doc(alias = "_bsmumswim_entrypoint_5")]
pub fn paddle_hook<W: MumboSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        paddle_exit,
        paddle_enter,
        paddle_update,
        mumbo_interrupt,
    )
}

/// The rest's row of the state table (`D_80800B60_bsmumswim`, `bsmumswim_entrypoint_6`).
#[doc(alias = "bsmumswim_entrypoint_6")]
#[doc(alias = "_bsmumswim_entrypoint_6")]
pub fn rest_hook<W: MumboSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, rest_exit, rest_enter, rest_update, mumbo_interrupt)
}

/// The drone's row of the state table (`D_80800B70_bsmumswim`, `bsmumswim_entrypoint_7`).
#[doc(alias = "bsmumswim_entrypoint_7")]
#[doc(alias = "_bsmumswim_entrypoint_7")]
pub fn drone_hook<W: MumboSwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_interrupt_hook,
    )
}
