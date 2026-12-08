//! `actors::player::states::talon_trot` (TU `bs/btrot.c`, overlay `bsbtrot`): the talon trot, Banjo riding
//! on Kazooie's legs. This file holds the TU's helpers (the values picked by the shoes worn, the speeds
//! and durations, the trot's session, the interrupt handlers, the decision helpers and the footsteps),
//! the scratch views and the narrow service traits; [`movement`] holds the seven movement states (0x14,
//! 0x15, 0x16, 8, 0x17, 0x45 and 0x71) and their getters. The TU's other 32 functions are the second
//! unit's: [`situations`] holds the rest (0x79), the knocked-back state (0x7B) and the drone (0x9A), and
//! [`shoes`] the springy step shoes' jump (0x9C) and the claw clamber boots' states (0x95, 0x17C, 0x17B).
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1, §5.3): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook` (a `match` over
//! the script), and each update ends in one `set_state` (the original's 0, [`PlayerStateId::NONE`],
//! stays).
//!
//! Equivalence decisions:
//! - The session is [`enter_talon_trot_session`] (`func_80800538_bsbtrot`) and
//!   [`leave_talon_trot_session`] (`func_8080061C_bsbtrot`). Both are skipped when the neighbouring
//!   state has the trait [`StateTraits::TALON_TROT`] (`func_8009CA70(player, state, 0x40)` is
//!   [`StateMachine::previous_has`] and [`StateMachine::next_has`]).
//! - The session's two flags pass from one trot state to the next in the scratch: word 1 is
//!   `trot_on_wall` (the claw clamber boots' wall) and word 2 is `trot_end_requested`; only this TU
//!   reads them, so no state memory is made for them (`PlayerStatesWorld` has no method for them).
//!   The jump's and the fall's landing phase is word 0 (`trot_landing_phase`), the slide's lock on
//!   the jump float 0 (`trot_slide_lock`).
//! - A call without arguments (`func_80800538_bsbtrot()`, `func_8080061C_bsbtrot()`,
//!   `func_80800120_bsbtrot()`, `func_80800C20_bsbtrot()`) passes the player still in `$a0`; a K&R
//!   function declared with a result and without `return` (`func_808001B8_bsbtrot`,
//!   `func_80800C20_bsbtrot`, `func_80800DC4_bsbtrot`) hands the callee's value through. The port
//!   passes the player and returns the value.
//! - The floats the C passes as bit patterns through `int` parameters (`0x3CF5C28F`, `0x3F800000`,
//!   `0x447A0000`, `0x41400000`) are the floats 0.03, 1.0, 1000.0 and 12.0.
//! - The original's reads of the controller's values go through the player's animation block; the
//!   shoes' mode, the stick, the physics, the pitch, the roll, the yaw, the flags, the face, the traction
//!   override, the hit spheres, the step timers, the state machine, the interrupt block and the
//!   animation controller are blocks of the player and run for real. What the original asks of other
//!   owners' code (the conditions of the collision and the input, the sounds, the footsteps, the dust and
//!   the shoes' services, the drone, the state's change) is the narrow traits [`TalonTrotStates`] and
//!   [`TalonTrotEffects`]: the existing worlds of those owners are far wider than the thirty-odd calls
//!   made here (the concrete world implements these by calling the owners' functions; the verification
//!   adapter by stubs).
//! - The states other units own are named by private constants here (`CLAW_CLAMBER_WALK` and so on); the
//!   unit that owns a state declares its [`PlayerStateId`] constant.
//!
//! [`StateMachine::previous_has`]: crate::actors::player::state_machine::StateMachine::previous_has
//! [`StateMachine::next_has`]: crate::actors::player::state_machine::StateMachine::next_has

pub mod movement;
pub mod shoes;
pub mod situations;

pub use movement::{
    talon_trot_end_enter, talon_trot_end_exit, talon_trot_end_hook, talon_trot_end_update,
    talon_trot_enter, talon_trot_exit, talon_trot_fall_enter, talon_trot_fall_exit,
    talon_trot_fall_hook, talon_trot_fall_interrupt, talon_trot_fall_update, talon_trot_hook,
    talon_trot_idle_enter, talon_trot_idle_exit, talon_trot_idle_hook, talon_trot_idle_update,
    talon_trot_jump_enter, talon_trot_jump_exit, talon_trot_jump_hook, talon_trot_jump_interrupt,
    talon_trot_jump_update, talon_trot_slide_enter, talon_trot_slide_exit, talon_trot_slide_hook,
    talon_trot_slide_interrupt, talon_trot_slide_update, talon_trot_start_interrupt,
    talon_trot_update, talon_trot_walk_enter, talon_trot_walk_exit, talon_trot_walk_hook,
    talon_trot_walk_update,
};

pub use shoes::{
    TalonTrotShoesBounds, TalonTrotShoesServices, claw_clamber_idle_enter, claw_clamber_idle_exit,
    claw_clamber_idle_hook, claw_clamber_idle_update, claw_clamber_jump_enter,
    claw_clamber_jump_exit, claw_clamber_jump_hook, claw_clamber_jump_update,
    claw_clamber_walk_enter, claw_clamber_walk_exit, claw_clamber_walk_hook,
    claw_clamber_walk_update, enter_claw_clamber_session, leave_claw_clamber_session,
    set_clamber_jump_phase, set_springy_jump_phase, springy_step_jump_enter,
    springy_step_jump_exit, springy_step_jump_hook, springy_step_jump_interrupt,
    springy_step_jump_update,
};
pub use situations::{
    TalonTrotSituationBounds, TalonTrotSituations, play_trot_idle_loop, talon_trot_drone_enter,
    talon_trot_drone_exit, talon_trot_drone_hook, talon_trot_drone_interrupt,
    talon_trot_drone_update, talon_trot_knocked_enter, talon_trot_knocked_exit,
    talon_trot_knocked_hook, talon_trot_knocked_interrupt, talon_trot_knocked_update,
    talon_trot_rest_enter, talon_trot_rest_exit, talon_trot_rest_hook, talon_trot_rest_update,
};

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::collision::Medium;
use crate::actors::player::input::Intent;
use crate::actors::player::input::conditions::shoes_mode_is;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::state_machine::form_data::locked_rest_state;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerIntentId,
    PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayerStateTimerId, PlayersState, ShoesMode,
    StateTraits, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::{fmod, lerp, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;

// ===================================================================== names

impl PlayerStateId {
    /// The talon trot's standing state (row 0x15; U1's table of the group's names).
    pub const TALON_TROT_IDLE: Self = Self(0x15);
    /// The talon trot's walk (row 0x16).
    pub const TALON_TROT_WALK: Self = Self(0x16);
    /// The talon trot's jump (row 8).
    pub const TALON_TROT_JUMP: Self = Self(0x08);
    /// The talon trot's end (row 0x17).
    pub const TALON_TROT_END: Self = Self(0x17);
    /// The talon trot's slide (row 0x45).
    pub const TALON_TROT_SLIDE: Self = Self(0x45);
    /// The talon trot's fall (row 0x71).
    pub const TALON_TROT_FALL: Self = Self(0x71);
}

impl InterruptId {
    /// The trot is to end and the sender is told the interrupt was taken (case 0x8D; proposed); the code 0x12
    /// (`DROP_CARRIED`) ends the trot without the reply.
    pub const END_TROT_REPLY: Self = Self(0x8D);
    /// The claw clamber boots meet a wall (case 0x58; proposed).
    pub const CLAMBER_WALL: Self = Self(0x58);
}

/// The claw clamber walk (row 0x17C; the next unit declares the constant).
const CLAW_CLAMBER_WALK: PlayerStateId = PlayerStateId(0x17C);
/// The claw clamber jump (row 0x95; the next unit declares the constant).
const CLAW_CLAMBER_JUMP: PlayerStateId = PlayerStateId(0x95);
/// The springy step shoes' jump (row 0x9C; the next unit declares the constant).
const SPRINGY_STEP_JUMP: PlayerStateId = PlayerStateId(0x9C);
/// The state the end of a trot's animation goes to (row 1: the standing state).
const STAND_STATE: PlayerStateId = PlayerStateId(1);
/// The state a stick pushed after the end goes to (row 2: the walk).
const WALK_STATE: PlayerStateId = PlayerStateId(2);
/// The fall's state (row 0x2F).
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
/// The state the jump's and the fall's tail goes to in water (row 0x4C).
const WATER_LANDING_STATE: PlayerStateId = PlayerStateId(0x4C);
/// The state of a fall that will hurt (row 0x3D).
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);
/// The feathery flap (row 0x10), asked for in the jump's air.
const FEATHERY_FLAP_STATE: PlayerStateId = PlayerStateId(0x10);
/// The rat-a-tat rap (row 0x11), asked for in the jump's air.
const RAT_A_TAT_RAP_STATE: PlayerStateId = PlayerStateId(0x11);

/// The state-timer 3 (cleared when the session ends).
const SESSION_TIMER: PlayerStateTimerId = PlayerStateTimerId(3);
/// The jump button.
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
/// The button that takes the shoes off.
const SHOES_OFF_BUTTON: ControllerButton = ControllerButton::B;
/// The button whose release ends the trot.
const TROT_BUTTON: ControllerButton = ControllerButton::Z;

// ============================================================== the services

/// What the trot asks of other owners' code about the player's conditions, the state machine and the
/// controls: one method per original callee (the verification adapter answers by stubs).
pub trait TalonTrotStates {
    /// `bakey_pressed`. Whether the button went down in this frame; `false` while it is locked.
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_released`. Whether the button went up in this frame.
    fn button_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bs_setState`. Changes the state; [`PlayerStateId::NONE`] stays.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_8009FFD8`. The animation's update mode, the yaw's, the turn's and the physics'.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `baphysics_set_type`. Changes the physics' mode (the integrators' own enter and leave run).
    fn set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
    /// `func_8009D3A8` (with 1). The ideal pitch and roll follow the floor's slope.
    fn align_to_floor(&mut self, player: PlayerSlot);
    /// `func_8008DF8C`. Whether the player lands within `max_height`.
    fn about_to_land(&mut self, player: PlayerSlot, max_height: i32) -> bool;
    /// `player_isStable`. Whether the player stands on a floor.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `player_inWater`. Whether the player is in water.
    fn in_water(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DD04`. Whether the player falls from a great height.
    fn falling_far(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DF18`. Whether the player slides on a steep floor.
    fn sliding_on_steep(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E260`. Whether the fall will hurt.
    fn will_take_fall_damage(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E124`. Whether a control lock is in force.
    fn is_locked(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008D3B0`. Whether the player may take off (the flight).
    fn can_take_off(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DE24`. Whether the floor's material bits are 0xE00.
    fn on_material_e00(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E1A0`. Whether the surface under the player is of the kind 0x18.
    fn on_surface_kind_18(&mut self, player: PlayerSlot) -> bool;
    /// `bainput_should_enter_first_person`, `bainput_func_80097DF4` and `bainput_func_80097F08`:
    /// whether the intent is wanted ([`Intent::EnterFirstPerson`], [`Intent::AirFlap`] and
    /// [`Intent::RatATatRap`]).
    fn wants(&mut self, player: PlayerSlot, intent: Intent) -> bool;
    /// `_badrone_entrypoint_24`. Asks the drone to look; the state it answers.
    fn request_drone(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId;
    /// `func_800A02DC`. The state a state change is turned into by the player's flags.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `_bashoessuck_entrypoint_5`. Tries to attach the claw clamber boots to a wall path at the point.
    fn attach_to_clamber(&mut self, player: PlayerSlot, point: &Vec3) -> bool;
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle turned by the view of the player's camera.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_800963C0`. The normal of the floor under the player.
    fn floor_normal(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800962B0`. Sets the floor the collision tracker treats as wading (the byte as it comes).
    fn set_wading_floor(&mut self, player: PlayerSlot, value: u8);
    /// `baphysics_reset_gravity`. The gravity back to the default.
    fn reset_gravity(&mut self, player: PlayerSlot);
}

/// What the trot asks of the effects (the sounds, the footsteps and the dust) and of the shoes.
pub trait TalonTrotEffects {
    /// `func_8009DE38`. A sound on the player's voice source.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009D874`. The squawk of a trot's start.
    fn play_squawk(&mut self, player: PlayerSlot);
    /// `func_8009FE58`. Tells the footsteps the surface and the state's kind.
    fn refresh_footsteps(&mut self, player: PlayerSlot);
    /// `func_800A2CE8`. The step sound of the kind at a mark of the animation.
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `func_800A2D2C`. As [`TalonTrotEffects::step_at_frame`] for the claw clamber boots.
    fn step_variant_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `_badust_entrypoint_1`. A puff at one foot and then the other.
    fn puff_alternating(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_20`. The turbo trainers' dust.
    fn turbo_dust(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_18`. The left foot's puff.
    fn left_foot_puff(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_19`. The right foot's puff.
    fn right_foot_puff(&mut self, player: PlayerSlot);
    /// `func_8009D658`. The slide's sound loop.
    fn play_slide_loop(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_6`. Changes the shoes' mode.
    fn set_shoes(&mut self, player: PlayerSlot, mode: ShoesMode);
    /// `_bashoes_entrypoint_15`. The shoes' part of the enter of a state that keeps the shoes.
    fn enter_shoes_state(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_14`. The shoes' part of the leave of a state that keeps the shoes.
    fn leave_shoes_state(&mut self, player: PlayerSlot);
}

/// The trot's bound bundle: what the TU's functions call on the world (the second unit of the
/// TU, the wonderwing's and the rest's states, shares it).
pub trait TalonTrotBounds: AnimationBounds + TalonTrotStates + TalonTrotEffects {}

impl<W> TalonTrotBounds for W where W: AnimationBounds + TalonTrotStates + TalonTrotEffects {}

// ================================================================ the scratch

/// The jump's and the fall's landing phase (+0x15C).
fn trot_landing_phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

fn set_trot_landing_phase(scratch: &mut StateScratch, phase: u32) {
    scratch.words[0] = phase;
}

/// Whether the trot hangs on the claw clamber boots' wall (+0x160): set by the interrupt 0x58,
/// cleared when the trot starts; the next unit's states read it too.
fn trot_on_wall(scratch: &StateScratch) -> bool {
    scratch.words[1] != 0
}

fn set_trot_on_wall(scratch: &mut StateScratch, on_wall: bool) {
    scratch.words[1] = u32::from(on_wall);
}

/// Whether the trot is to end (+0x164): set by the interrupts 0x12 and 0x8D, cleared when the trot
/// starts; the next unit's states read it too.
fn trot_end_requested(scratch: &StateScratch) -> bool {
    scratch.words[2] != 0
}

fn set_trot_end_requested(scratch: &mut StateScratch, requested: bool) {
    scratch.words[2] = u32::from(requested);
}

/// The slide's lock on the jump (+0x16C, seconds left).
fn trot_slide_lock(scratch: &StateScratch) -> f32 {
    scratch.floats[0]
}

fn set_trot_slide_lock(scratch: &mut StateScratch, seconds: f32) {
    scratch.floats[0] = seconds;
}

// ================================================================== the helpers

/// Picks a value by the shoes worn (`func_80800000_bsbtrot`, `func_80800070_bsbtrot`: the same
/// function for `int` and for `float`): the claw clamber boots first, then the turbo trainers, then
/// the springy step shoes, else the normal one. The modes exclude each other; the order is the
/// original's.
#[doc(alias = "func_80800000_bsbtrot")]
#[doc(alias = "func_80800070_bsbtrot")]
pub fn by_shoes<W: PlayersState, T: Copy>(
    world: &W,
    player: PlayerSlot,
    normal: T,
    turbo: T,
    springy: T,
    claw: T,
) -> T {
    if shoes_mode_is(world, player, ShoesMode::CLAW_CLAMBER_BOOTS) {
        return claw;
    }
    if shoes_mode_is(world, player, ShoesMode::TURBO_TRAINERS) {
        return turbo;
    }
    if shoes_mode_is(world, player, ShoesMode::SPRINGY_STEP_SHOES) {
        return springy;
    }
    normal
}

/// The trot's voice (`func_808000DC_bsbtrot`): the first foot's is lower than the second's.
#[doc(alias = "func_808000DC_bsbtrot")]
pub fn play_trot_voice<W: TalonTrotEffects>(world: &mut W, player: PlayerSlot, first: bool) {
    let pitch = if first { 0.96 } else { 1.04 };
    world.play_voice(player, 0x4433, pitch);
}

/// Takes the shoes off when B is pressed (`func_80800120_bsbtrot`, K&R; declared `s32` without
/// `return`): the shoes go back to the available mode.
#[doc(alias = "func_80800120_bsbtrot")]
pub fn take_off_shoes_on_b<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    if world.button_pressed(player, SHOES_OFF_BUTTON) && world.player(player).wears_shoes() {
        world.set_shoes(player, ShoesMode::AVAILABLE);
    }
}

/// The fastest the trot goes (`func_80800164_bsbtrot`): 300 on the floor material 0xE00, else by the
/// shoes (700, turbo 1000).
#[doc(alias = "func_80800164_bsbtrot")]
pub fn trot_max_speed<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    if world.on_material_e00(player) {
        return 300.0;
    }
    by_shoes(world, player, 700.0, 1000.0, 700.0, 700.0)
}

/// The slowest the trot goes (`func_808001B8_bsbtrot`; declared `f32` without `return`: the value of
/// the callee is the result): by the shoes (30, turbo 80), whatever the floor.
#[doc(alias = "func_808001B8_bsbtrot")]
pub fn trot_min_speed<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    by_shoes(world, player, 30.0, 80.0, 30.0, 30.0)
}

/// The walk animation's duration at the fast end (`func_808001EC_bsbtrot`): 0.7 on the floor material
/// 0xE00, else by the shoes.
#[doc(alias = "func_808001EC_bsbtrot")]
pub fn walk_fast_duration<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    if world.on_material_e00(player) {
        return 0.7;
    }
    by_shoes(world, player, 0.34, 0.29, 0.7, 0.53)
}

/// The walk animation's duration at the slow end (`func_80800248_bsbtrot`): 0.8 on the floor material
/// 0xE00, else by the shoes.
#[doc(alias = "func_80800248_bsbtrot")]
pub fn walk_slow_duration<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    if world.on_material_e00(player) {
        return 0.8;
    }
    by_shoes(world, player, 0.56, 0.51, 1.2, 1.4)
}

/// Plays the animation from where the current one is, when it is another (`func_808002A4_bsbtrot`,
/// K&R): the new animation starts at the controller's current timer.
#[doc(alias = "func_808002A4_bsbtrot")]
pub fn switch_trot_animation<W: TalonTrotBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
) {
    let controller = world.player_mut(player).animation.controller_mut();
    if controller.animation_id() != animation {
        controller.set_animation_index(animation as i16);
        let timer = controller.animation_timer();
        controller.set_start(timer);
        controller.start();
    }
}

/// The interrupt of the standing and walking states (`func_80800308_bsbtrot`, also the claw clamber
/// states'): the interrupts 0x12 and 0x8D ask the trot to end (0x8D answers that it was taken); 0x58
/// attaches the claw clamber boots to the wall when the walk meets one; any other is answered as a
/// state does.
#[doc(alias = "func_80800308_bsbtrot")]
pub fn talon_trot_interrupt<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).state.interrupt() {
        // The trot ends on the carried-drop code (0x12) as well.
        InterruptId::DROP_CARRIED => {
            set_trot_end_requested(&mut world.player_mut(player).scratch, true);
        }
        InterruptId::END_TROT_REPLY => {
            let block = world.player_mut(player);
            set_trot_end_requested(&mut block.scratch, true);
            block.state.set_reply(InterruptReply::ACCEPTED);
        }
        InterruptId::CLAMBER_WALL => {
            let block = world.player(player);
            if !trot_on_wall(&block.scratch)
                && shoes_mode_is(world, player, ShoesMode::CLAW_CLAMBER_BOOTS)
            {
                let state = world.player(player).state.current();
                if state == PlayerStateId::TALON_TROT_WALK || state == CLAW_CLAMBER_JUMP {
                    let point = world.player(player).interrupt.position();
                    if world.attach_to_clamber(player, &point) {
                        set_trot_on_wall(&mut world.player_mut(player).scratch, true);
                        world.set_state(player, CLAW_CLAMBER_WALK);
                    }
                }
            }
        }
        _ => world.answer_interrupt(player),
    }
}

/// The interrupt of the rest state (`func_808003F0_bsbtrot`, the next unit's 0x79): the interrupt
/// 0x8D asks the trot to end first, then goes the way of [`talon_trot_interrupt`]; any other is
/// answered as a state does.
#[doc(alias = "func_808003F0_bsbtrot")]
pub fn talon_trot_rest_interrupt<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == InterruptId::END_TROT_REPLY {
        set_trot_end_requested(&mut world.player_mut(player).scratch, true);
        talon_trot_interrupt(world, player);
    } else {
        world.answer_interrupt(player);
    }
}

/// The speed the stick asks for (`func_80800438_bsbtrot`): 0 in the dead zone, else the zone's
/// position over the slowest to the fastest the trot goes.
#[doc(alias = "func_80800438_bsbtrot")]
pub fn apply_trot_speed<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).stick.zone_position();
    if world.player(player).stick.zone() == StickZone::Dead {
        world.player_mut(player).physics.set_target_speed(0.0);
    } else {
        let min_speed = trot_min_speed(world, player);
        let max_speed = trot_max_speed(world, player);
        let speed = lerp(position, min_speed, max_speed);
        world.player_mut(player).physics.set_target_speed(speed);
    }
}

/// The floor the tracker treats as wading while the turbo trainers run (`func_808004B4_bsbtrot`,
/// K&R): the turbo trainers on the first zone past 0.8.
#[doc(alias = "func_808004B4_bsbtrot")]
pub fn update_turbo_floor<W: PlayersState + TalonTrotStates>(world: &mut W, player: PlayerSlot) {
    let turbo = shoes_mode_is(world, player, ShoesMode::TURBO_TRAINERS);
    let block = world.player(player);
    let wading =
        turbo && block.stick.zone() == StickZone::First && block.stick.zone_position() > 0.8;
    world.set_wading_floor(player, u8::from(wading));
}

/// The start of a trot state (`func_80800538_bsbtrot`, K&R): unless the state before was a trot state,
/// the shoes' enter, the stick's zones, the face, the pitch's and the roll's rates, the flag 3, the
/// traction, the model's facing and the hit spheres are set, and the two flags of the session cleared.
#[doc(alias = "func_80800538_bsbtrot")]
pub fn enter_talon_trot_session<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let previous_is_trot = world
        .player(player)
        .state
        .previous_has(&world.players().state_table, StateTraits::TALON_TROT);
    if previous_is_trot {
        return;
    }
    world.enter_shoes_state(player);
    let block = world.player_mut(player);
    block.stick.set_zone_max(0, 0.03);
    block.stick.set_zone_max(1, 1.0);
    block.appearance.set_expression(1);
    block.appearance.set_leg_pose(1);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    block.flags.set(PlayerFlagId::DAMAGE_FLOOR_SAFE);
    block.traction_override.set(Medium::SpecialGround, 1, 0.24);
    block.set_model_facing(2);
    block.hit_spheres.save();
    set_trot_on_wall(&mut block.scratch, false);
    set_trot_end_requested(&mut block.scratch, false);
}

/// The end of a trot state (`func_8080061C_bsbtrot`, K&R): unless the state after is a trot state, the
/// hit spheres, the facing, the zones, the face, the pitch, the roll, the flag 3, the traction and the
/// shoes are put back; the state timer 3 is cleared unless the player is being removed. The turbo
/// floor is updated first and cleared at once (both writes are kept).
#[doc(alias = "func_8080061C_bsbtrot")]
pub fn leave_talon_trot_session<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let next = world.player(player).state.next();
    let next_is_trot = world
        .player(player)
        .state
        .next_has(&world.players().state_table, StateTraits::TALON_TROT);
    if next_is_trot {
        return;
    }
    let block = world.player_mut(player);
    block.hit_spheres.restore();
    block.set_model_facing(1);
    block.stick.reset_zones();
    block.appearance.set_expression(0);
    block.appearance.set_leg_pose(0);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.flags.clear(PlayerFlagId::DAMAGE_FLOOR_SAFE);
    if next != PlayerStateId::REMOVED {
        block.state_timers.set(SESSION_TIMER, 0.0);
    }
    update_turbo_floor(world, player);
    world.set_wading_floor(player, 0);
    let block = world.player_mut(player);
    block
        .animation
        .set_update_mode(PlayerAnimUpdateMode::NORMAL);
    block.traction_override.set(Medium::SpecialGround, 0, 0.0);
    world.leave_shoes_state(player);
}

/// Whether the trot is to end (`func_80800710_bsbtrot`, K&R): it was asked to, or the shoes are not
/// worn and Z was released.
#[doc(alias = "func_80800710_bsbtrot")]
pub fn trot_end_wanted<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) -> bool {
    if trot_end_requested(&world.player(player).scratch) {
        return true;
    }
    if world.player(player).wears_shoes() {
        return false;
    }
    world.button_released(player, TROT_BUTTON)
}

/// The state a press of the jump button leads to (`func_8080075C_bsbtrot`): while the flag 0x0F is set
/// the state stays as it was; else the take-off, the springy step shoes' jump, the claw clamber
/// boots' jump or the trot's own. The first that applies.
#[doc(alias = "func_8080075C_bsbtrot")]
pub fn trot_jump_state<W: TalonTrotBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    if world.player(player).flags.get(PlayerFlagId::FALL_HANDLED) != 0 {
        return next;
    }
    if world.can_take_off(player) {
        return PlayerStateId::TAKE_OFF;
    }
    if shoes_mode_is(world, player, ShoesMode::SPRINGY_STEP_SHOES) {
        return SPRINGY_STEP_JUMP;
    }
    if shoes_mode_is(world, player, ShoesMode::CLAW_CLAMBER_BOOTS) {
        return CLAW_CLAMBER_JUMP;
    }
    PlayerStateId::TALON_TROT_JUMP
}

/// The state the start and the standing updates decide on (`func_808007E0_bsbtrot`): the stick, the
/// first person, the fall, the end, the jump, the slide and the water, each overriding the one
/// before (the last that applies wins).
#[doc(alias = "func_808007E0_bsbtrot")]
pub fn trot_next_state<W: TalonTrotBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut state = next;
    if world.player(player).stick.zone() != StickZone::Dead {
        state = if trot_on_wall(&world.player(player).scratch) {
            CLAW_CLAMBER_WALK
        } else {
            PlayerStateId::TALON_TROT_WALK
        };
    }
    if world.wants(player, Intent::EnterFirstPerson) {
        state = world.request_drone(player, DroneRequest::Look);
    }
    if !trot_on_wall(&world.player(player).scratch) && world.falling_far(player) {
        state = PlayerStateId::TALON_TROT_FALL;
    }
    if trot_end_wanted(world, player) {
        state = PlayerStateId::TALON_TROT_END;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        state = trot_jump_state(world, player, state);
    }
    if !trot_on_wall(&world.player(player).scratch) && world.sliding_on_steep(player) {
        state = PlayerStateId::TALON_TROT_SLIDE;
    }
    if world.in_water(player) {
        state = PlayerStateId::SWIM;
    }
    state
}

/// The walk's footsteps (`func_808008D0_bsbtrot`, K&R): the shoes' puffs at their marks of the
/// animation, the trot's voice at the marks 0.2 past the steps' and the step sounds at the steps'
/// phases (the claw clamber boots' variant for them).
///
/// The marks are code literals: the default phases are 0.7781 and 0.2781, the springy step shoes'
/// 0.1783 and 0.6583; the sums are made in `f32`.
#[doc(alias = "func_808008D0_bsbtrot")]
pub fn trot_footsteps<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let mut plain_steps = true;
    let mut phase_1 = 0.7781_f32;
    let mut phase_2 = 0.2781_f32;
    match world.player(player).shoes.mode() {
        ShoesMode::TURBO_TRAINERS => world.turbo_dust(player),
        ShoesMode::CLAW_CLAMBER_BOOTS => plain_steps = false,
        ShoesMode::SPRINGY_STEP_SHOES => {
            phase_2 = 0.6583;
            phase_1 = 0.1783;
            if world
                .player(player)
                .animation
                .controller()
                .has_passed(0.6583)
            {
                world.right_foot_puff(player);
            }
            if world
                .player(player)
                .animation
                .controller()
                .has_passed(0.1783)
            {
                world.left_foot_puff(player);
            }
        }
        _ => {
            let controller = world.player(player).animation.controller();
            if controller.has_passed(0.2115) || controller.has_passed(0.7115) {
                world.puff_alternating(player);
            }
        }
    }
    if world
        .player(player)
        .animation
        .controller()
        .has_passed(fmod(phase_2 + 0.2, 1.0))
    {
        play_trot_voice(world, player, true);
    }
    if world
        .player(player)
        .animation
        .controller()
        .has_passed(fmod(phase_1 + 0.2, 1.0))
    {
        play_trot_voice(world, player, false);
    }
    if plain_steps {
        world.step_at_frame(player, phase_2, 4);
        world.step_at_frame(player, phase_1, 3);
    } else {
        world.step_variant_at_frame(player, phase_2, 4);
        world.step_variant_at_frame(player, phase_1, 3);
    }
}

/// The standing animation by the shoes (`func_80800C20_bsbtrot`, K&R; declared `int` without
/// `return`: the value of [`by_shoes`] is the result).
#[doc(alias = "func_80800C20_bsbtrot")]
pub fn idle_animation<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    by_shoes(world, player, 0x26, 0x26, 0x29B, 0x86)
}

/// The walking animation by the shoes (`func_80800DC4_bsbtrot`; declared `int` without `return`: the
/// value of [`by_shoes`] is the result).
#[doc(alias = "func_80800DC4_bsbtrot")]
pub fn walk_animation<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    by_shoes(world, player, 0x15, 0x44, 0x29C, 0xA1)
}

/// The walk animation's speed range and scale (`func_80800DF4_bsbtrot`, K&R): the durations at the
/// slowest and the fastest speed, and on the surface kind 0x18 a scale from 0.6 to 0.9 by the speed's
/// ratio, else 1.
#[doc(alias = "func_80800DF4_bsbtrot")]
pub fn set_walk_animation_speed<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let min_speed = trot_min_speed(world, player);
    let max_speed = trot_max_speed(world, player);
    let slow = walk_slow_duration(world, player);
    let fast = walk_fast_duration(world, player);
    world
        .player_mut(player)
        .animation
        .set_speed_range(min_speed, max_speed, slow, fast);
    if world.on_surface_kind_18(player) {
        let ratio = world.player(player).physics.speed_ratio();
        world
            .player_mut(player)
            .animation
            .set_duration_scale(remap_clamped(ratio, 0.0, 1.0, 0.6, 0.9));
    } else {
        world.player_mut(player).animation.set_duration_scale(1.0);
    }
}

/// The interrupt of the end state (`func_8080163C_bsbtrot`): the interrupts 0x1A, 0x1B, 0x29 and 0x2B
/// are ignored; any other is answered as a state does.
#[doc(alias = "func_8080163C_bsbtrot")]
pub fn talon_trot_end_interrupt<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    const IGNORED: [InterruptId; 4] = [
        InterruptId(0x1A),
        InterruptId(0x1B),
        InterruptId(0x29),
        InterruptId(0x2B),
    ];
    if IGNORED.contains(&world.player(player).state.interrupt()) {
        return;
    }
    world.answer_interrupt(player);
}

// ============================================================= shared by movement

/// The control lock's rest state (`_badata_entrypoint_30` of `func_8009CC68`): the state of the rest
/// the control lock in force puts the player in.
fn locked_rest<W: PlayersState>(world: &W, player: PlayerSlot) -> PlayerStateId {
    let lock = world.player(player).control_locks.top();
    locked_rest_state(lock)
}

/// Switches the rotate-camera-left intent: the trot's start switches it off, its updates and its end
/// on again.
fn enable_camera_rotation<W: PlayersState>(world: &mut W, player: PlayerSlot, on: bool) {
    world
        .player_mut(player)
        .action_input
        .enable(PlayerIntentId::ROTATE_CAMERA_LEFT, on);
}

/// The frame time in seconds (`func_800D8FF8`).
fn frame_delta<W: EngineWorld>(world: &W) -> f32 {
    world.frame_time().delta()
}

#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;
