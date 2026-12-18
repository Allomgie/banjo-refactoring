//! `actors::transformations::vehicle_swim` (TUs `bs/tntswim.c`, overlay `bstntswim`, and
//! `bs/vanswim.c`, overlay `bsvanswim`): the water states of the detonator and the van. The two
//! TUs are the same code with the other family's session, interrupt and state ids (4d §6.1: 12 of
//! 12 functions copied): sink (the first state in water, its speed from the height of the fall),
//! tread water, swim, and the rest and drone states while swimming.
//!
//! The shape is G11's: the hooks are generic over a vehicle `V:` [`SwimVehicle`] (the family's
//! session, its interrupts, the state ids it hands over to, and the detonator's extra test of the
//! detonation request); [`DetonatorSwim`] and [`VanSwim`] implement it. Each original keeps its
//! getter (`detonator_*_hook`, `van_*_hook`), which hands out the hooks instantiated with its
//! vehicle. A generic item carries both TUs' aliases (the two updates that differ, tread and
//! swim, differ by [`SwimVehicle::detonation`] only).
//!
//! Equivalence decisions:
//! - A float the C passes as its bit pattern through an `int` is the float it stands for (G3):
//!   6.5, 0.8, 500.0, 5.0, 0.9, 1.1.
//! - A call without its arguments (`_bsrest_entrypoint_14()`, `func_8009BC34()`,
//!   `baanim_getAnimCtrlPtr()`, `func_80800114_*()`, …) passes the player still in `$a0` (G4); a
//!   hook or helper declared `int` without `return` returns nothing (G5).
//! - The hooks' `next` state is `PlayerStateId::NONE` unless a test sets it; the last test that
//!   holds wins (the original assigns in order), and `set_state(NONE)` changes nothing.
//! - The sink's speed is the scratch float at +0x16C (`sink_speed_mut`); nothing else of the
//!   scratch is used.
//! - The tread update's two random draws are two separate `if`s: the frame-counter test comes
//!   first and short-circuits the draw, and the second test draws again even when the first
//!   succeeded.
//! - The van's rest and drone getters have no caller in the game (decomp dd255b2); they are the
//!   original entry points and are kept.
//! - The 4c callees of level 4 are the methods of the narrow trait [`SwimServices`] (one per
//!   original callee; the concrete world forwards each to the owner's function, the verification
//!   adapter stubs them). The rest and drone states, the session's detonation test and the
//!   family's own interrupts are the detonator's and the van's items on main.

use crate::actors::player::appearance::model::BodyPart;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::lifecycle::common::height_above_water;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::states::kazooie::hook_of;
use crate::actors::player::states::rest::{RestBounds, enter_rest, leave_rest, update_rest};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    StateTraits, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{
    DetonatorBounds, DetonatorEffects, DetonatorStates, DetonatorWorld, detonation_requested,
    detonator_interrupt, drone_interrupt_hook, enter_detonator_session, leave_detonator_session,
    update_detonator_session,
};
use crate::actors::transformations::van::states::{
    VanBounds, enter_van_session, leave_van_session, update_van_session, van_drone_interrupt,
    van_interrupt,
};
use bt_core::math::scalar::{lerp, max_f32, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::particles::manager::EmitterId;

// ===================================================================== names

impl PlayerStateId {
    /// The detonator's treading water (`bs/tntswim.c`, N1).
    pub const DETONATOR_TREAD_WATER: Self = Self(0x10F);
    /// The detonator's swim (`bs/tntswim.c`, N1).
    pub const DETONATOR_SWIM: Self = Self(0x110);
    /// The drone state while the detonator swims (`bs/tntswim.c`, N1).
    pub const DETONATOR_SWIM_DRONE: Self = Self(0x63);
    /// The rest state while the detonator swims (`bs/tntswim.c`, N1).
    pub const DETONATOR_SWIM_REST: Self = Self(0x64);
}

/// The button that jumps out of the water (`bakey_pressed(player, 8)`).
const JUMP_BUTTON: ControllerButton = ControllerButton::A;

/// The voice sound of treading water (N3, `func_8009DEC0`'s sound 0x46F).
const TREAD_SOUND: i32 = 0x46F;
/// The voice sound of a swimming stroke (N3, `func_8009DE74`'s sound 0x40C).
const STROKE_SOUND: i32 = 0x40C;

/// The animation the sink and the tread play (0xE7), looped.
const TREAD_ANIMATION: i32 = 0xE7;
/// The animation the swim plays (0xE8), looped.
const SWIM_ANIMATION: i32 = 0xE8;

// ================================================================== services

/// The 4c callees of level 4 that the swim states call, one method per original (the concrete
/// world forwards each to the owner's function; the verification adapter stubs them).
pub trait SwimServices {
    /// `func_800DC0C0`. A random float in `[0, 1)`.
    fn next_unit(&mut self) -> f32;
    /// `func_8001210C`. The frame counter masked.
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `func_80092C00` (part 1) and `func_80092C24` (part 2): a point of the player's model.
    fn body_point(&mut self, player: PlayerSlot, part: BodyPart) -> Vec3;
    /// `func_8009FBB0`. An emitter of air bubbles at a point, at the player's water height.
    fn air_bubble_emitter(&mut self, player: PlayerSlot, point: &Vec3, half_size: f32)
    -> EmitterId;
    /// `func_800BA930`. Sets the velocity box of an emitter's particles.
    fn set_velocity_box(&mut self, emitter: EmitterId, low: [i16; 3], high: [i16; 3]);
    /// `func_8009FC34`. A ripple at the player's position, of a size.
    fn ripples_at_player(&mut self, player: PlayerSlot, size: i32);
    /// `func_8009FD24`. A splash at the player's feet (`on`: from the feet, else another point).
    fn splash_at_feet(&mut self, player: PlayerSlot, on: bool);
    /// `func_800961AC`. Changes the collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `baphysics_set_type`. Changes the physics' integrator (the old mode's leave function, the
    /// new one's enter function).
    fn set_physics_type(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
    /// `baphysics_reset_terminal_velocity`.
    fn reset_terminal_velocity(&mut self, player: PlayerSlot);
    /// `func_800A046C`. Drops the pending request of a held jiggy's dance.
    fn cancel_held_jiggy_dance(&mut self, player: PlayerSlot);
    /// `func_8009DEC0`. A voice sound at a pitch and a volume drawn between two each.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_8009DE74`. A voice sound at a pitch drawn between two.
    fn play_voice_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
    );
}

/// T3. The bound of the swim states' functions: the detonator's bounds (which the van's contain)
/// and the services above.
pub trait SwimBounds: DetonatorBounds + SwimServices {}

impl<W> SwimBounds for W where W: DetonatorBounds + SwimServices {}

// ================================================================== the vehicle

/// T1 (G11, 4d §6.1). What differs between the two TUs: the states the hooks hand over to, the
/// family's session, its interrupts and the detonation test.
pub trait SwimVehicle<W> {
    /// The treading water's state (N1).
    const TREAD: PlayerStateId;
    /// The swim's state (N1).
    const SWIM: PlayerStateId;
    /// The idle on land the hooks go to when the player is out of the water.
    const LAND_IDLE: PlayerStateId;
    /// The jump out of the water.
    const JUMP_OUT: PlayerStateId;
    /// The family's session enter (`bstnt_entrypoint_3`, `bsvan_entrypoint_1`).
    fn enter_session(world: &mut W, player: PlayerSlot);
    /// The family's session leave (`bstnt_entrypoint_2`, `bsvan_entrypoint_0`).
    fn leave_session(world: &mut W, player: PlayerSlot);
    /// The family's session update (`bstnt_entrypoint_4`, `bsvan_entrypoint_3`).
    fn update_session(world: &mut W, player: PlayerSlot);
    /// The family's interrupt hook (`bstnt_entrypoint_10`, `bsvan_entrypoint_8`).
    fn interrupt(world: &mut W, player: PlayerSlot);
    /// The drone state's interrupt (`_bsdrone_entrypoint_3`, `bsvan_entrypoint_9`).
    fn drone_interrupt(world: &mut W, player: PlayerSlot);
    /// The detonator's extra test in tread and swim: `Some(DETONATOR_DETONATE)` when
    /// `detonation_requested`; the van: always `None` (no call).
    fn detonation(world: &mut W, player: PlayerSlot) -> Option<PlayerStateId>;
}

/// The detonator as the swimmer (`bs/tntswim.c`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DetonatorSwim;

/// The van as the swimmer (`bs/vanswim.c`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VanSwim;

impl<W: SwimBounds> SwimVehicle<W> for DetonatorSwim {
    const TREAD: PlayerStateId = PlayerStateId::DETONATOR_TREAD_WATER;
    const SWIM: PlayerStateId = PlayerStateId::DETONATOR_SWIM;
    const LAND_IDLE: PlayerStateId = PlayerStateId::DETONATOR_IDLE;
    const JUMP_OUT: PlayerStateId = PlayerStateId::DETONATOR_JUMP;

    fn enter_session(world: &mut W, player: PlayerSlot) {
        enter_detonator_session(world, player);
    }

    fn leave_session(world: &mut W, player: PlayerSlot) {
        leave_detonator_session(world, player);
    }

    fn update_session(world: &mut W, player: PlayerSlot) {
        update_detonator_session(world, player);
    }

    fn interrupt(world: &mut W, player: PlayerSlot) {
        detonator_interrupt(world, player);
    }

    fn drone_interrupt(world: &mut W, player: PlayerSlot) {
        drone_interrupt_hook(world, player);
    }

    fn detonation(world: &mut W, player: PlayerSlot) -> Option<PlayerStateId> {
        detonation_requested(world, player).then_some(PlayerStateId::DETONATOR_DETONATE)
    }
}

impl<W: SwimBounds + VanBounds> SwimVehicle<W> for VanSwim {
    const TREAD: PlayerStateId = PlayerStateId::VAN_TREAD_WATER;
    const SWIM: PlayerStateId = PlayerStateId::VAN_SWIM;
    const LAND_IDLE: PlayerStateId = PlayerStateId::VAN_IDLE;
    const JUMP_OUT: PlayerStateId = PlayerStateId::VAN_JUMP;

    fn enter_session(world: &mut W, player: PlayerSlot) {
        enter_van_session(world, player);
    }

    fn leave_session(world: &mut W, player: PlayerSlot) {
        leave_van_session(world, player);
    }

    fn update_session(world: &mut W, player: PlayerSlot) {
        update_van_session(world, player);
    }

    fn interrupt(world: &mut W, player: PlayerSlot) {
        van_interrupt(world, player);
    }

    fn drone_interrupt(world: &mut W, player: PlayerSlot) {
        van_drone_interrupt(world, player);
    }

    fn detonation(_world: &mut W, _player: PlayerSlot) -> Option<PlayerStateId> {
        None
    }
}

// ================================================================ the scratch

/// T2. +0x16C (`unk16C`): the sink's vertical speed.
fn sink_speed_mut(scratch: &mut StateScratch) -> &mut f32 {
    &mut scratch.floats[0]
}

// ================================================================== the helpers

/// Plays an animation as a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
fn play_loop_smooth<W: SwimBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
}

/// Air bubbles at a point of the player's model, drifting in a box (`func_80800000_bstntswim`,
/// `func_80800000_bsvanswim`): in water only, from one of two points of the model drawn by a coin
/// toss.
#[doc(alias = "func_80800000_bstntswim")]
#[doc(alias = "func_80800000_bsvanswim")]
pub fn spawn_swim_bubbles<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    if !world.player(player).collision.water_found() {
        return;
    }
    let point = if world.next_unit() > 0.5 {
        world.body_point(player, BodyPart(1))
    } else {
        world.body_point(player, BodyPart(2))
    };
    let emitter = world.air_bubble_emitter(player, &point, 0.0);
    world.set_velocity_box(emitter, [-60, -100, -60], [60, 0, 60]);
    DetonatorEffects::spawn_particles(world, emitter, 1);
}

/// The speed the stick asks for in the water (`func_808000B0_bstntswim`,
/// `func_808000B0_bsvanswim`): none in the dead zone, else between 30 and 200 by the stick's
/// position.
#[doc(alias = "func_808000B0_bstntswim")]
#[doc(alias = "func_808000B0_bsvanswim")]
pub fn apply_swim_stick_speed<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    if block.stick.zone() == StickZone::Dead {
        block.physics.set_target_speed(0.0);
    } else {
        block.physics.set_target_speed(lerp(position, 30.0, 200.0));
    }
}

/// Enters the water (`func_80800114_bstntswim`, `func_80800114_bsvanswim`, K&R): the family's
/// session, then, unless the previous state was in the water too, the water's gravity and terminal
/// velocity and the collision mode of the sweep in water.
#[doc(alias = "func_80800114_bstntswim")]
#[doc(alias = "func_80800114_bsvanswim")]
pub fn enter_water<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    V::enter_session(world, player);
    let block = world.player(player);
    if block
        .state
        .previous_has(&world.players().state_table, StateTraits::IN_WATER)
    {
        return;
    }
    world.player_mut(player).physics.set_gravity(100.0);
    world
        .player_mut(player)
        .physics
        .set_terminal_velocity(133.33);
    world.set_collision_mode(player, CollisionMode::SWEEP_IN_WATER);
}

/// Leaves the water (`func_80800174_bstntswim`, `func_80800174_bsvanswim`, K&R; declared `int`
/// without a `return`): unless the next state is in the water too, the terminal velocity and the
/// gravity are put back and the collision mode is the plain sweep; then the family's session
/// leave.
#[doc(alias = "func_80800174_bstntswim")]
#[doc(alias = "func_80800174_bsvanswim")]
pub fn leave_water<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if !block
        .state
        .next_has(&world.players().state_table, StateTraits::IN_WATER)
    {
        world.reset_terminal_velocity(player);
        DetonatorWorld::reset_gravity(world, player);
        world.set_collision_mode(player, CollisionMode::SWEEP);
    }
    V::leave_session(world, player);
}

// ----------------------------------------------------------- sink (0x111 / 0x11D)

/// The sink's exit (`func_808001CC_bstntswim`, `func_808001CC_bsvanswim`; declared `s32` without a
/// `return`): gravity and terminal velocity back to their defaults, the plain sweep, the family's
/// session leave.
#[doc(alias = "func_808001CC_bstntswim")]
#[doc(alias = "func_808001CC_bsvanswim")]
pub fn sink_exit<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    world.reset_fall_limits(player);
    world.set_collision_mode(player, CollisionMode::SWEEP);
    V::leave_session(world, player);
}

/// The sink's enter (`func_80800200_bstntswim`, `func_80800200_bsvanswim`): no gravity, a terminal
/// velocity of −399.99 and the sweep in water; the sink speed follows the height of the fall above
/// the water (−300 at 40 or less, −1200 at 1000 or more) and is the vertical velocity.
#[doc(alias = "func_80800200_bstntswim")]
#[doc(alias = "func_80800200_bsvanswim")]
pub fn sink_enter<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    V::enter_session(world, player);
    world.player_mut(player).physics.set_gravity(0.0);
    world
        .player_mut(player)
        .physics
        .set_terminal_velocity(-399.99);
    world.set_collision_mode(player, CollisionMode::SWEEP_IN_WATER);
    world.player_mut(player).physics.set_approach_rate(2.0);
    world.cancel_held_jiggy_dance(player);
    let height = height_above_water(world, player);
    play_loop_smooth(world, player, TREAD_ANIMATION, 6.5);
    let speed = remap_clamped(height, 40.0, 1000.0, -300.0, -1200.0);
    let block = world.player_mut(player);
    *sink_speed_mut(&mut block.scratch) = speed;
    block.physics.set_vertical_velocity(speed);
    DetonatorStates::set_modes(
        world,
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
}

/// The sink's update (`func_808002D0_bstntswim`, `func_808002D0_bsvanswim`): bubbles 60 above the
/// player; a falling speed slows by a tenth of itself, at least 50; stable or no longer falling
/// → tread water; out of the water → the idle on land.
#[doc(alias = "func_808002D0_bstntswim")]
#[doc(alias = "func_808002D0_bsvanswim")]
pub fn sink_update<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let mut point = world.player(player).position.get();
    point.y += 60.0;
    let emitter = world.air_bubble_emitter(player, &point, 20.0);
    world.set_velocity_box(emitter, [-30, -30, -30], [30, 30, 30]);
    DetonatorEffects::spawn_particles(world, emitter, 1);
    let block = world.player_mut(player);
    if *sink_speed_mut(&mut block.scratch) < 0.0 {
        let speed = sink_speed_mut(&mut block.scratch);
        *speed += max_f32(speed.abs() * 0.1, 50.0);
        let speed = *speed;
        block.physics.set_vertical_velocity(speed);
    }
    if block.is_stable() {
        next = V::TREAD;
    }
    if block.in_water() == 0 {
        next = V::LAND_IDLE;
    }
    if block.physics.vertical_velocity() >= 0.0 {
        next = V::TREAD;
    }
    V::update_session(world, player);
    DetonatorStates::set_state(world, player, next);
}

// ----------------------------------------------------------- tread water (0x10F / 0x11B)

/// The tread's enter (`func_8080042C_bstntswim`, `func_8080042C_bsvanswim`): the water's entry,
/// the animation 0xE7 looped, a bounded yaw speed and no target speed.
#[doc(alias = "func_8080042C_bstntswim")]
#[doc(alias = "func_8080042C_bsvanswim")]
pub fn tread_enter<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    enter_water::<W, V>(world, player);
    play_loop_smooth(world, player, TREAD_ANIMATION, 6.5);
    DetonatorStates::set_modes(
        world,
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(500.0, 5.0);
    block.physics.set_target_speed(0.0);
}

/// The tread's update (`func_8080049C_bstntswim`, `func_8080049C_bsvanswim`):
/// ripples and bubbles now and then, a stroke's voice at the animation's start, then the stick's
/// first zone → swim; out of the water → the idle on land; the detonator's detonation request;
/// held at the surface and the jump button → the jump out. The detonator's test comes after the
/// out-of-water test and before the jump-out ([`SwimVehicle::detonation`]).
#[doc(alias = "func_8080049C_bstntswim")]
#[doc(alias = "func_8080049C_bsvanswim")]
pub fn tread_update<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.frame_masked(7) == 0 && world.next_unit() < 0.5 {
        world.ripples_at_player(player, 1);
    }
    if world.frame_masked(7) == 0 && world.next_unit() < 0.5 {
        spawn_swim_bubbles(world, player);
    }
    if world.player(player).animation.is_at(0.01) {
        world.play_voice_random(player, TREAD_SOUND, 0.85, 1.15, 16000, 16000);
    }
    if world.player(player).stick.zone() == StickZone::First {
        next = V::SWIM;
    }
    if world.player(player).in_water() == 0 {
        next = V::LAND_IDLE;
    }
    if let Some(detonation) = V::detonation(world, player) {
        next = detonation;
    }
    if jump_out_asked(world, player) {
        next = V::JUMP_OUT;
    }
    V::update_session(world, player);
    DetonatorStates::set_state(world, player, next);
}

/// The tread's exit (`func_808005FC_bstntswim`, `func_808005E8_bsvanswim`).
#[doc(alias = "func_808005FC_bstntswim")]
#[doc(alias = "func_808005E8_bsvanswim")]
pub fn tread_exit<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    leave_water::<W, V>(world, player);
}

/// Whether the player is held at the water's surface and the jump button went down
/// (`func_80096500`, `bakey_pressed(player, 8)`).
fn jump_out_asked<W: SwimBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.player(player).collision.clamped()
        && DetonatorStates::button_pressed(world, player, JUMP_BUTTON)
}

// ----------------------------------------------------------- swim (0x110 / 0x11C)

/// The swim's enter (`func_80800630_bstntswim`, `func_8080061C_bsvanswim`): the water's entry, the
/// animation 0xE8 looped, the root bone, the duration and speed ranges the strokes scale over, the
/// yaw's follow mode 3, a bounded yaw speed, the turn mode 1 and the physics type 2.
#[doc(alias = "func_80800630_bstntswim")]
#[doc(alias = "func_8080061C_bsvanswim")]
pub fn swim_enter<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    enter_water::<W, V>(world, player);
    play_loop_smooth(world, player, SWIM_ANIMATION, 0.8);
    let block = world.player_mut(player);
    block.animation.set_update_mode(PlayerAnimUpdateMode(2));
    block.animation.set_duration_range(0.3, 1.5);
    block.animation.set_speed_range(30.0, 200.0, 0.8, 0.45);
    block.yaw.set_update_mode(YawUpdateMode(3));
    block.yaw.set_bounded_speed(500.0, 5.0);
    block.turn_control.set_mode(TurnMode(1));
    world.set_physics_type(player, PlayerPhysicsMode(2));
}

/// The swim's update (`func_808006E4_bstntswim`, `func_808006D0_bsvanswim`): splashes at 0.38
/// and 0.88 of the stroke, the voice at 0.2 and 0.7, the stick's speed; the dead zone → tread
/// water; out of the water → the idle on land; the detonator's detonation request; held at the
/// surface and the jump button → the jump out.
#[doc(alias = "func_808006E4_bstntswim")]
#[doc(alias = "func_808006D0_bsvanswim")]
pub fn swim_update<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.38) {
        world.splash_at_feet(player, true);
    }
    if world.player(player).animation.is_at(0.88) {
        world.splash_at_feet(player, false);
    }
    if world.player(player).animation.is_at(0.2) {
        world.play_voice_random_pitch(player, STROKE_SOUND, 0.9, 1.1);
    }
    if world.player(player).animation.is_at(0.7) {
        world.play_voice_random_pitch(player, STROKE_SOUND, 0.9, 1.1);
    }
    apply_swim_stick_speed(world, player);
    if world.player(player).stick.zone() == StickZone::Dead {
        next = V::TREAD;
    }
    if world.player(player).in_water() == 0 {
        next = V::LAND_IDLE;
    }
    if let Some(detonation) = V::detonation(world, player) {
        next = detonation;
    }
    if jump_out_asked(world, player) {
        next = V::JUMP_OUT;
    }
    V::update_session(world, player);
    DetonatorStates::set_state(world, player, next);
}

/// The swim's exit (`func_80800830_bstntswim`, `func_80800808_bsvanswim`).
#[doc(alias = "func_80800830_bstntswim")]
#[doc(alias = "func_80800808_bsvanswim")]
pub fn swim_exit<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    leave_water::<W, V>(world, player);
}

// ----------------------------------------------------------- rest while swimming (0x64)

/// The rest's exit (`func_80800864_bstntswim`, `func_8080083C_bsvanswim`): the rest's leave, then
/// the water's.
#[doc(alias = "func_80800864_bstntswim")]
#[doc(alias = "func_8080083C_bsvanswim")]
pub fn rest_exit<W: SwimBounds + RestBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_water::<W, V>(world, player);
}

/// The rest's enter (`func_8080088C_bstntswim`, `func_80800864_bsvanswim`): the water's entry,
/// then the rest's.
#[doc(alias = "func_8080088C_bstntswim")]
#[doc(alias = "func_80800864_bsvanswim")]
pub fn rest_enter<W: SwimBounds + RestBounds, V: SwimVehicle<W>>(
    world: &mut W,
    player: PlayerSlot,
) {
    enter_water::<W, V>(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_808008B4_bstntswim`, `func_8080088C_bsvanswim`; declared without a
/// `return`): when the rest is over → tread water.
#[doc(alias = "func_808008B4_bstntswim")]
#[doc(alias = "func_8080088C_bsvanswim")]
pub fn rest_update<W: SwimBounds + RestBounds, V: SwimVehicle<W>>(
    world: &mut W,
    player: PlayerSlot,
) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = V::TREAD;
    }
    V::update_session(world, player);
    DetonatorStates::set_state(world, player, next);
}

// ----------------------------------------------------------- drone while swimming (0x63)

/// The drone's enter (`func_8080090C_bstntswim`, `func_808008E4_bsvanswim`): the water's entry,
/// then the drone's.
#[doc(alias = "func_8080090C_bstntswim")]
#[doc(alias = "func_808008E4_bsvanswim")]
pub fn drone_enter<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    enter_water::<W, V>(world, player);
    DetonatorStates::drone_enter(world, player);
}

/// The drone's update (`func_80800934_bstntswim`, `func_8080090C_bsvanswim`): the drone's, then
/// the family's session update.
#[doc(alias = "func_80800934_bstntswim")]
#[doc(alias = "func_8080090C_bsvanswim")]
pub fn drone_update<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_update(world, player);
    V::update_session(world, player);
}

/// The drone's exit (`func_8080095C_bstntswim`, `func_80800934_bsvanswim`): the drone's, then the
/// water's.
#[doc(alias = "func_8080095C_bstntswim")]
#[doc(alias = "func_80800934_bsvanswim")]
pub fn drone_exit<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_exit(world, player);
    leave_water::<W, V>(world, player);
}

// ================================================================ the table's hooks

/// The table's entry for the family's interrupt (`bstnt_entrypoint_10`, `bsvan_entrypoint_8`),
/// as the swim's rows hold it (G6; public, so that the verification adapter names it).
pub fn vehicle_interrupt_hook<W: SwimBounds, V: SwimVehicle<W>>(world: &mut W, player: PlayerSlot) {
    V::interrupt(world, player);
}

/// The table's entry for the drone's interrupt (`_bsdrone_entrypoint_3`, `bsvan_entrypoint_9`)
/// (G6).
pub fn vehicle_drone_interrupt_hook<W: SwimBounds, V: SwimVehicle<W>>(
    world: &mut W,
    player: PlayerSlot,
) {
    V::drone_interrupt(world, player);
}

/// The four hooks of a row of a state table of the detonator or the van.
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    Some(hook_of(script, exit, enter, update, interrupt))
}

fn sink_row<W: SwimBounds, V: SwimVehicle<W>>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        sink_exit::<W, V>,
        sink_enter::<W, V>,
        sink_update::<W, V>,
        vehicle_interrupt_hook::<W, V>,
    )
}

fn tread_row<W: SwimBounds, V: SwimVehicle<W>>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        tread_exit::<W, V>,
        tread_enter::<W, V>,
        tread_update::<W, V>,
        vehicle_interrupt_hook::<W, V>,
    )
}

fn swim_row<W: SwimBounds, V: SwimVehicle<W>>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        swim_exit::<W, V>,
        swim_enter::<W, V>,
        swim_update::<W, V>,
        vehicle_interrupt_hook::<W, V>,
    )
}

fn rest_row<W: SwimBounds + RestBounds, V: SwimVehicle<W>>(
    script: StateScript,
) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit::<W, V>,
        rest_enter::<W, V>,
        rest_update::<W, V>,
        vehicle_interrupt_hook::<W, V>,
    )
}

fn drone_row<W: SwimBounds, V: SwimVehicle<W>>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit::<W, V>,
        drone_enter::<W, V>,
        drone_update::<W, V>,
        vehicle_drone_interrupt_hook::<W, V>,
    )
}

/// The detonator's sink row of the state table (`bstntswim_entrypoint_0`).
#[doc(alias = "bstntswim_entrypoint_0")]
pub fn detonator_sink_hook<W: SwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    sink_row::<W, DetonatorSwim>(script)
}

/// The detonator's tread water row (`bstntswim_entrypoint_1`).
#[doc(alias = "bstntswim_entrypoint_1")]
pub fn detonator_tread_hook<W: SwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    tread_row::<W, DetonatorSwim>(script)
}

/// The detonator's swim row (`bstntswim_entrypoint_2`).
#[doc(alias = "bstntswim_entrypoint_2")]
pub fn detonator_swim_hook<W: SwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    swim_row::<W, DetonatorSwim>(script)
}

/// The detonator's rest row while swimming (`bstntswim_entrypoint_3`).
#[doc(alias = "bstntswim_entrypoint_3")]
pub fn detonator_swim_rest_hook<W: SwimBounds + RestBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    rest_row::<W, DetonatorSwim>(script)
}

/// The detonator's drone row while swimming (`bstntswim_entrypoint_4`).
#[doc(alias = "bstntswim_entrypoint_4")]
pub fn detonator_swim_drone_hook<W: SwimBounds>(script: StateScript) -> Option<StateHook<W>> {
    drone_row::<W, DetonatorSwim>(script)
}

/// The van's sink row of the state table (`bsvanswim_entrypoint_0`).
#[doc(alias = "bsvanswim_entrypoint_0")]
pub fn van_sink_hook<W: SwimBounds + VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    sink_row::<W, VanSwim>(script)
}

/// The van's tread water row (`bsvanswim_entrypoint_1`).
#[doc(alias = "bsvanswim_entrypoint_1")]
pub fn van_tread_hook<W: SwimBounds + VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    tread_row::<W, VanSwim>(script)
}

/// The van's swim row (`bsvanswim_entrypoint_2`).
#[doc(alias = "bsvanswim_entrypoint_2")]
pub fn van_swim_hook<W: SwimBounds + VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    swim_row::<W, VanSwim>(script)
}

/// The van's rest row while swimming (`bsvanswim_entrypoint_3`). No caller in the game (decomp
/// dd255b2).
#[doc(alias = "bsvanswim_entrypoint_3")]
pub fn van_swim_rest_hook<W: SwimBounds + VanBounds + RestBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    rest_row::<W, VanSwim>(script)
}

/// The van's drone row while swimming (`bsvanswim_entrypoint_4`). No caller in the game (decomp
/// dd255b2).
#[doc(alias = "bsvanswim_entrypoint_4")]
pub fn van_swim_drone_hook<W: SwimBounds + VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    drone_row::<W, VanSwim>(script)
}

#[cfg(test)]
mod tests;
