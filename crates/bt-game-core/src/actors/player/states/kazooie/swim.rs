//! `actors::player::states::kazooie::swim` (TU `bs/kaz/paddle.c`, overlay `bskazpaddle`): Kazooie
//! alone on the water's surface. Six states: the entry from above (0x160), the idle (0x15D), the
//! paddle (0x15E), the one-shot animation on B (0x15F), the rest (0x65) and the drone (0x66) in
//! water; plan `4d/s3/kazooie_swim.md`.
//!
//! Every state sets the water's physics up around itself ([`enter_water`], [`leave_water`]): when
//! the state before (after) is not one of the water's (trait 1, [`StateTraits::IN_WATER`]), the
//! family's own entry or exit runs and gravity, terminal velocity, the stick's zones, the collision
//! mode and the depth stack are set (put back).
//!
//! The copied parts of the unit's second TU (`bs/mum/swim.c`, Mumbo on the surface) are written
//! once (Q-4d-6): the paddle's speed ([`set_paddle_speed`]), the entry's exit ([`entry_exit`]), the
//! entry's set-up ([`begin_entry`]) and frame ([`entry_step`]), all taking what differs (the
//! animation, the states to go on to) as parameters. They are reached through the narrow trait
//! [`KazooieSwimServices`], which Mumbo's module bounds on as well.
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; a hook takes the world and the
//!   slot. The state table's four hooks are the six getters `*_hook`.
//! - The entry's sink speed is the scratch float at +0x16C (index 0, T1).
//! - The calls into other units' functions are the methods of [`KazooieSwimServices`], one per
//!   original callee; the calls that are methods of the player's own blocks are made directly.
//!   Five methods of the trait repeat a method of [`KazooieServices`] under another name
//!   (`swim_*`), so that a world that implements both is never ambiguous.
//! - The random draws (the idle's ripple) and the frame counter are the world's services, so the
//!   oracle compares them.
//! - The idle's interrupt answer and the one-shot's are the default answer of the family
//!   ([`StateAnswers::answer_interrupt`]); the drone's is the drone's own.

use super::ids::{IN_WATER, KAZOOIE_IDLE, KAZOOIE_JUMP};
use super::{KazooieBounds, KazooieServices};
use super::{enter_kazooie_state, hook_of, leave_kazooie_state, pressed, wants};
use crate::actors::player::input::Intent;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::lifecycle::common::height_above_water;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateHook,
    StateScript, StateTraits, TurnMode, YawUpdateMode,
};
use bt_assets::anim::AnimationSettings;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::{lerp, max_f32, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;
use bt_render::particles::manager::EmitterId;

/// The states of the water that no other family names (the numbers are the original's).
pub mod swim_ids {
    use crate::actors::player::PlayerStateId;

    /// 0x15E: the paddle.
    pub const KAZOOIE_SWIM_PADDLE: PlayerStateId = PlayerStateId(0x15E);
    /// 0x15F: the one-shot animation.
    pub const KAZOOIE_SWIM_ONE_SHOT: PlayerStateId = PlayerStateId(0x15F);
}

use swim_ids::{KAZOOIE_SWIM_ONE_SHOT, KAZOOIE_SWIM_PADDLE};

/// The scratch float the entry sinks with (+0x16C).
const SINK_SPEED: usize = 0;

/// The animations of the states (the numbers are the original's asset indices).
const PADDLE_ANIMATION: i32 = 0x139;
const ONE_SHOT_ANIMATION: i32 = 0x13A;
/// The entry's animation is the paddle's (0x139).
const ENTRY_ANIMATION: i32 = PADDLE_ANIMATION;

/// The water's gravity and terminal velocity.
const WATER_GRAVITY: f32 = 100.0;
const WATER_TERMINAL_VELOCITY: f32 = 133.33;

/// What the unit's two translation units ask of other owners' code, one method per original callee
/// (the oracle stubs each at its address; plan `s3/kazooie_swim` §9). A new narrow trait (note 12):
/// the concrete world forwards each method to its owner's function. Mumbo's module bounds on it
/// as well, since the copied parts are shared.
pub trait KazooieSwimServices {
    /// The core's random generator (`EngineWorld::rng_mut`; the draw of `func_800DC0C0`).
    fn swim_rng_mut(&mut self) -> &mut Rng;
    /// `func_8001210C`. The frame counter masked.
    fn swim_masked_frames(&mut self, mask: i32) -> i32;
    /// `func_800961AC`. Sets the collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_8009BC34`. The gravity and the terminal velocity back to their defaults.
    fn reset_fall_limits(&mut self, player: PlayerSlot);
    /// `baphysics_reset_gravity`. The gravity back to its default.
    fn swim_reset_gravity(&mut self, player: PlayerSlot);
    /// `baphysics_reset_terminal_velocity`. The terminal velocity back to its default.
    fn swim_reset_terminal_velocity(&mut self, player: PlayerSlot);
    /// `baphysics_set_type`. The physics' mode.
    fn swim_set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
    /// `func_8009C128`. Where the player is.
    fn own_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009FBB0`. The air bubbles' emitter of a player at a point.
    fn spawn_player_air_bubbles(
        &mut self,
        player: PlayerSlot,
        point: &Vec3,
        half_size: f32,
    ) -> EmitterId;
    /// `func_800BA930`. The box the emitter's particles start moving in (minimum, maximum).
    fn set_emitter_velocity_box(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
    /// `func_800BA22C`. Starts the emitter with a number of particles.
    fn start_emitter(&mut self, emitter: EmitterId, count: i32);
    /// `func_8009FC34`. A ripple at the player.
    fn spawn_player_ripple(&mut self, player: PlayerSlot, size: i32);
    /// `func_8009FD24`. A splash at the player.
    fn spawn_player_splash(&mut self, player: PlayerSlot, from_feet: i32);
    /// `func_800A4DA4`. Forces the camera into a mode.
    fn force_camera(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A4E30`. Gives the camera back.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `func_80092C00`, `func_80092C24`. A point of the player's model, by its number (1 is the
    /// mouth, 2 the beak).
    fn model_point(&mut self, player: PlayerSlot, point: i32) -> Vec3;
    /// `func_8009DE74`. A sound on the voice source at a pitch drawn between two.
    fn play_voice_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
    );
    /// `func_8009DEC0`. A sound on the voice source, the pitch and the volume each drawn between
    /// two.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `bs_setState` (the entry's copy of [`KazooieServices::set_state`]).
    fn swim_set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `player_isStable` (the entry's copy of [`KazooieServices::is_stable`]).
    fn swim_is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `player_inWater` (the entry's copy of [`KazooieServices::in_water`]).
    fn swim_in_water(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A046C` (the entry's copy of [`KazooieServices::cancel_held_jiggy_dance`]).
    fn swim_cancel_held_jiggy_dance(&mut self, player: PlayerSlot);
    /// `func_80096500`. Whether the player is clamped against a wall (the collision's flag).
    fn is_clamped(&mut self, player: PlayerSlot) -> bool;
    /// `_badrone_entrypoint_30`. Whether the player looks and is not in the water.
    fn looks_on_land(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009FFD8` (the entry's copy of [`KazooieServices::set_modes`]).
    fn swim_set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
}

/// The bound of the water's states of Kazooie alone.
pub trait KazooieSwimBounds: KazooieBounds + KazooieSwimServices {}

impl<W> KazooieSwimBounds for W where W: KazooieBounds + KazooieSwimServices {}

/// The bound of the parts Mumbo shares with Kazooie: the player's blocks and the services.
pub trait SwimEntryBounds: PlayersState + KazooieSwimServices {}

impl<W> SwimEntryBounds for W where W: PlayersState + KazooieSwimServices {}

/// The water's exit (`func_80800000_bskazpaddle`): unless the next state is one of the water's,
/// gravity and terminal velocity are put back, the collision mode and the stick's zones too, the
/// depth stack is popped and the family's exit runs.
#[doc(alias = "func_80800000_bskazpaddle")]
pub fn leave_water<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .next_has(table, StateTraits::IN_WATER)
    {
        return;
    }
    world.swim_reset_terminal_velocity(player);
    world.swim_reset_gravity(player);
    world.set_collision_mode(player, 1);
    let block = world.player_mut(player);
    block.stick.set_three_zones();
    block.water.pop_depths();
    leave_kazooie_state(world, player);
}

/// The water's enter (`func_80800068_bskazpaddle`): unless the state before was one of the water's,
/// the family's enter runs and gravity, terminal velocity, the stick's zones, the collision mode
/// and the depth stack are set for the surface.
#[doc(alias = "func_80800068_bskazpaddle")]
pub fn enter_water<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .previous_has(table, StateTraits::IN_WATER)
    {
        return;
    }
    enter_kazooie_state(world, player);
    let block = world.player_mut(player);
    block.physics.set_gravity(WATER_GRAVITY);
    block.physics.set_terminal_velocity(WATER_TERMINAL_VELOCITY);
    block.stick.set_zone_max(0, 0.03);
    block.stick.set_zone_max(1, 1.0);
    world.set_collision_mode(player, 3);
    world.player_mut(player).water.push_depths(30.0, 50.0);
}

/// The paddle's speed (`func_80800100_bskazpaddle`, `func_808000B0_bsmumswim`; the same code): the
/// target speed is zero in the stick's centre zone, else the stick's position in the zone mapped
/// between 30 and 350.
#[doc(alias = "func_80800100_bskazpaddle")]
#[doc(alias = "func_808000B0_bsmumswim")]
pub fn set_paddle_speed<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let stick = &world.player(player).stick;
    let position = stick.zone_position();
    let centred = stick.zone() == StickZone::Dead;
    let physics = &mut world.player_mut(player).physics;
    if centred {
        physics.set_target_speed(0.0);
        return;
    }
    physics.set_target_speed(lerp(position, 30.0, 350.0));
}

/// The entry's exit (`func_80800164_bskazpaddle`; Mumbo's entry exit calls it first): the fall
/// limits and the collision mode back.
#[doc(alias = "func_80800164_bskazpaddle")]
pub fn entry_exit<W: SwimEntryBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_fall_limits(player);
    world.set_collision_mode(player, 1);
}

/// The body of both entries' enter (the second half of `func_80800190_bskazpaddle` and of
/// `bsmumswim_entrypoint_1`): no gravity, a terminal speed below the sinking one, the collision
/// mode 3, the approach rate 2, the held dance cancelled; the animation starts at a fixed point
/// and the sink speed follows the height above the water (40 to 1000 maps to -300 to -1200).
pub fn begin_entry<W: SwimEntryBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    settings: &AnimationSettings,
) {
    let block = world.player_mut(player);
    block.physics.set_gravity(0.0);
    block.physics.set_terminal_velocity(-399.99);
    world.set_collision_mode(player, 3);
    world.player_mut(player).physics.set_approach_rate(2.0);
    world.swim_cancel_held_jiggy_dance(player);
    let height = height_above_water(world, player);
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    controller.reset(settings);
    controller.set_animation_index(animation as i16);
    controller.set_playback_type(PlaybackType::Loop);
    controller.set_duration(1.2);
    controller.set_start(0.6412);
    controller.start();
    let sink = remap_clamped(height, 40.0, 1000.0, -300.0, -1200.0);
    block.scratch.floats[SINK_SPEED] = sink;
    block.physics.set_vertical_velocity(sink);
    world.swim_set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
}

/// The frame of both entries (the update of `func_808002A0_bskazpaddle` and of
/// `bsmumswim_entrypoint_2`): a bubble emitter above the player, the sink speed raised towards 0
/// while below it, then the state to go on to: `settled` when the player stands firm or is no
/// longer sinking, `on_land` when out of the water (the last that holds wins).
pub fn entry_step<W: SwimEntryBounds>(
    world: &mut W,
    player: PlayerSlot,
    settled: PlayerStateId,
    on_land: PlayerStateId,
) {
    let mut next = PlayerStateId::NONE;
    let mut position = world.own_position(player);
    position.y += 60.0;
    let emitter = world.spawn_player_air_bubbles(player, &position, 20.0);
    world.set_emitter_velocity_box(emitter, [-30, -30, -30], [30, 30, 30]);
    world.start_emitter(emitter, 1);
    let sink = world.player(player).scratch.floats[SINK_SPEED];
    if sink < 0.0 {
        let sink = sink + max_f32(sink.abs() * 0.1, 50.0);
        let block = world.player_mut(player);
        block.scratch.floats[SINK_SPEED] = sink;
        block.physics.set_vertical_velocity(sink);
    }
    if world.swim_is_stable(player) {
        next = settled;
    }
    if !world.swim_in_water(player) {
        next = on_land;
    }
    if world.player(player).physics.vertical_velocity() >= 0.0 {
        next = settled;
    }
    world.swim_set_state(player, next);
}

/// The entry's enter (`func_80800190_bskazpaddle`): the entry's body with the paddle's animation.
#[doc(alias = "func_80800190_bskazpaddle")]
pub fn entry_enter<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    begin_entry(world, player, ENTRY_ANIMATION, &settings);
}

/// The entry's update (`func_808002A0_bskazpaddle`): the entry's frame, on to the idle, or to the
/// idle of the land when out of the water.
#[doc(alias = "func_808002A0_bskazpaddle")]
pub fn entry_update<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    entry_step(world, player, IN_WATER, KAZOOIE_IDLE);
}

/// A bubble emitter at a point (`func_808003F4_bskazpaddle`): the box 0 to 100 up, one particle.
#[doc(alias = "func_808003F4_bskazpaddle")]
pub fn spawn_paddle_bubble<W: KazooieSwimBounds>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
) {
    let emitter = world.spawn_player_air_bubbles(player, position, 40.0);
    world.set_emitter_velocity_box(emitter, [0, 100, 0], [0, 100, 0]);
    world.start_emitter(emitter, 1);
}

/// The exit of the paddle, the idle's and the one-shot's neighbours that only leave the water
/// (`func_80800448_bskazpaddle`, `func_80800818_bskazpaddle`; two identical copies).
#[doc(alias = "func_80800448_bskazpaddle")]
#[doc(alias = "func_80800818_bskazpaddle")]
pub fn water_exit<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    leave_water(world, player);
}

/// The paddle's enter (`func_80800468_bskazpaddle`): the water, the paddle's loop, the speed
/// ranges, the bounded yaw, the turn and the physics.
#[doc(alias = "func_80800468_bskazpaddle")]
pub fn paddle_enter<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    let settings = world.animation_settings();
    let block = world.player_mut(player);
    block
        .animation
        .play_loop_smooth(&settings, PADDLE_ANIMATION, 0.7);
    block.animation.set_update_mode(PlayerAnimUpdateMode(2));
    block.animation.set_duration_range(0.3, 1.5);
    block.animation.set_speed_range(30.0, 350.0, 1.0, 0.5);
    block.yaw.set_update_mode(YawUpdateMode(3));
    block.yaw.set_bounded_speed(500.0, 5.0);
    block.turn_control.set_mode(TurnMode(1));
    world.swim_set_physics_mode(player, PlayerPhysicsMode(2));
}

/// The paddle's update (`func_80800518_bskazpaddle`): bubbles at the beak and the mouth, the
/// stroke's sound at two points of the animation, the speed; then the idle when the stick is
/// centred, the land's idle out of the water, the one-shot on B, the land's jump on A while clamped
/// (the last that holds wins).
#[doc(alias = "func_80800518_bskazpaddle")]
pub fn paddle_update<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let beak = world.model_point(player, 2);
    spawn_paddle_bubble(world, player, &beak);
    let mouth = world.model_point(player, 1);
    spawn_paddle_bubble(world, player, &mouth);
    for point in [0.2, 0.7] {
        if world
            .player(player)
            .animation
            .controller()
            .has_passed(point)
        {
            world.play_voice_random_pitch(player, 0x40C, 0.9, 1.1);
        }
    }
    set_paddle_speed(world, player);
    if world.player(player).stick.zone() == StickZone::Dead {
        next = IN_WATER;
    }
    if !KazooieServices::in_water(world, player) {
        next = KAZOOIE_IDLE;
    }
    if pressed(world, player, ControllerButton::B) {
        next = KAZOOIE_SWIM_ONE_SHOT;
    }
    if world.is_clamped(player) && pressed(world, player, ControllerButton::A) {
        next = KAZOOIE_JUMP;
    }
    KazooieServices::set_state(world, player, next);
}

/// The idle's exit (`func_80800664_bskazpaddle`): the water's exit, then the camera back.
#[doc(alias = "func_80800664_bskazpaddle")]
pub fn idle_exit<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    leave_water(world, player);
    world.clear_forced_camera(player);
}

/// The idle's enter (`func_8080068C_bskazpaddle`): the water, the slow loop, the modes, the bounded
/// yaw, no speed and the camera forced to mode 8.
#[doc(alias = "func_8080068C_bskazpaddle")]
pub fn idle_enter<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, PADDLE_ANIMATION, 2.8);
    KazooieServices::set_modes(
        world,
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

/// The idle's update (`func_8080070C_bskazpaddle`): a ripple on one frame in eight with a draw;
/// then the paddle when the stick leaves the centre, the land's idle out of the water, the drone's
/// look in the first person, the one-shot on B, the jump on A while clamped (the last that holds
/// wins).
#[doc(alias = "func_8080070C_bskazpaddle")]
pub fn idle_update<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.swim_masked_frames(7) == 0 && world.swim_rng_mut().next_unit() < 0.5 {
        world.spawn_player_ripple(player, 1);
    }
    if world.player(player).stick.zone() == StickZone::First {
        next = KAZOOIE_SWIM_PADDLE;
    }
    if !KazooieServices::in_water(world, player) {
        next = KAZOOIE_IDLE;
    }
    if wants(world, player, Intent::EnterFirstPerson) {
        next = world.drone_state(player, DroneRequest::Look);
    }
    if pressed(world, player, ControllerButton::B) {
        next = KAZOOIE_SWIM_ONE_SHOT;
    }
    if world.is_clamped(player) && pressed(world, player, ControllerButton::A) {
        next = KAZOOIE_JUMP;
    }
    KazooieServices::set_state(world, player, next);
}

/// The one-shot's enter (`func_80800838_bskazpaddle`): the water, the animation once, the modes and
/// no speed.
#[doc(alias = "func_80800838_bskazpaddle")]
pub fn one_shot_enter<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, ONE_SHOT_ANIMATION, 2.4);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The one-shot's update (`func_80800894_bskazpaddle`): back to the idle when the animation passes
/// 0.9.
#[doc(alias = "func_80800894_bskazpaddle")]
pub fn one_shot_update<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.9) {
        next = IN_WATER;
    }
    KazooieServices::set_state(world, player, next);
}

/// The rest's exit (`func_808008EC_bskazpaddle`): the rest's end, then the water's exit.
#[doc(alias = "func_808008EC_bskazpaddle")]
pub fn rest_exit<W: KazooieSwimBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_water(world, player);
}

/// The rest's enter (`func_80800914_bskazpaddle`): the water, then the rest's start.
#[doc(alias = "func_80800914_bskazpaddle")]
pub fn rest_enter<W: KazooieSwimBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_8080093C_bskazpaddle`): the state the rest hands on to when it is over.
#[doc(alias = "func_8080093C_bskazpaddle")]
pub fn rest_update<W: KazooieSwimBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    KazooieServices::set_state(world, player, next);
}

/// The drone's enter (`func_80800990_bskazpaddle`): the water, then the drone's enter.
#[doc(alias = "func_80800990_bskazpaddle")]
pub fn drone_enter<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    KazooieServices::drone_enter(world, player);
}

/// The drone's update (`func_808009B8_bskazpaddle`): the land's idle when the look reaches land;
/// the drone's frame runs either way.
#[doc(alias = "func_808009B8_bskazpaddle")]
pub fn drone_update<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.looks_on_land(player) {
        next = KAZOOIE_IDLE;
    }
    KazooieServices::drone_update(world, player);
    KazooieServices::set_state(world, player, next);
}

/// The drone's exit (`func_808009FC_bskazpaddle`): the drone's exit, then the water's.
#[doc(alias = "func_808009FC_bskazpaddle")]
pub fn drone_exit<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_exit(world, player);
    leave_water(world, player);
}

/// The default answer of the family (the table entry `func_80099B94`, ported by 4c).
pub fn answer_interrupt_hook<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt(world, player);
}

/// The drone's interrupt (the table entry `_bsdrone_entrypoint_3`, s1/drone's stub).
pub fn drone_interrupt<W: KazooieSwimBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_interrupt(world, player);
}

/// The entry's row of the state table (`D_80800A50_bskazpaddle`, `bskazpaddle_entrypoint_0`).
#[doc(alias = "bskazpaddle_entrypoint_0")]
#[doc(alias = "_bskazpaddle_entrypoint_0")]
#[must_use]
pub fn entry_hook<W: KazooieSwimBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        entry_exit::<W>,
        entry_enter::<W>,
        entry_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The paddle's row of the state table (`D_80800A60_bskazpaddle`, `bskazpaddle_entrypoint_1`).
#[doc(alias = "bskazpaddle_entrypoint_1")]
#[doc(alias = "_bskazpaddle_entrypoint_1")]
#[must_use]
pub fn paddle_hook<W: KazooieSwimBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        water_exit::<W>,
        paddle_enter::<W>,
        paddle_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The idle's row of the state table (`D_80800A70_bskazpaddle`, `bskazpaddle_entrypoint_2`).
#[doc(alias = "bskazpaddle_entrypoint_2")]
#[doc(alias = "_bskazpaddle_entrypoint_2")]
#[must_use]
pub fn idle_hook<W: KazooieSwimBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        idle_exit::<W>,
        idle_enter::<W>,
        idle_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The one-shot's row of the state table (`D_80800A80_bskazpaddle`, `bskazpaddle_entrypoint_3`).
#[doc(alias = "bskazpaddle_entrypoint_3")]
#[doc(alias = "_bskazpaddle_entrypoint_3")]
#[must_use]
pub fn one_shot_hook<W: KazooieSwimBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        water_exit::<W>,
        one_shot_enter::<W>,
        one_shot_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The rest's row of the state table (`D_80800A90_bskazpaddle`, `bskazpaddle_entrypoint_4`).
#[doc(alias = "bskazpaddle_entrypoint_4")]
#[doc(alias = "_bskazpaddle_entrypoint_4")]
#[must_use]
pub fn rest_hook<W: KazooieSwimBounds + RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        rest_exit::<W>,
        rest_enter::<W>,
        rest_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The drone's row of the state table (`D_80800AA0_bskazpaddle`, `bskazpaddle_entrypoint_5`).
#[doc(alias = "bskazpaddle_entrypoint_5")]
#[doc(alias = "_bskazpaddle_entrypoint_5")]
#[must_use]
pub fn drone_hook<W: KazooieSwimBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        drone_exit::<W>,
        drone_enter::<W>,
        drone_update::<W>,
        drone_interrupt::<W>,
    )
}
