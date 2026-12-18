//! `actors::transformations::stony` (TU `bs/stonehead.c`, overlay `bsstonehead`): the states of
//! the Stony, Mayahem Temple's kickball form (transformation 8, class 3,
//! [`StateClass::STONY`]): death, drone, fall, jump, spin-out, knockback, rest, walk, idle, the
//! dash (the charge on B) and the "kicked" spin, with the family's session (the collision size,
//! the shadow, the egg option and the map's skip mask), the speed from the stick and the four
//! phase setters of the dash, the death, the fall and the jump.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook` (a `match`
//! over the script), and each update ends in at most one `set_state`. The services of other
//! owners' code the states call are the detonator family's traits (the state machine, the drone,
//! the rest, the knockback, the sounds; wave 4d's unit `t3/detonator`) and the narrow trait
//! [`StonyServices`] for the rest.
//!
//! Provenance:
//! - The original globals are the scratch's: word 0 (+0x15C) is the phase of the dash, the death,
//!   the fall and the jump (the other states keep none) and float 0 (+0x16C) is the speed of the
//!   dash and of the death. The eleven tables of four hooks (`D_80801630_bsstonehead` to
//!   `D_808016D0_bsstonehead`) are code: the getters' `match`. The family allocates no memory.
//! - The player's flag 0x20 is the attack flag the dash sets; the game flag 0x65A
//!   ([`GameFlag::KICKBALL_NO_JUMP`]) is set by the kickball minigame's controller and forbids
//!   the jump.
//!
//! Equivalence decisions:
//! - A float the C passes as its bit pattern through an `int` is the float it stands for (G3):
//!   the session's shadow scale keeps the bits (`0x3F666600` is not 0.9).
//! - A call without arguments (`func_80800060_bsstonehead()`, `_baspin_entrypoint_1()`, …)
//!   passes the player still in `$a0` (G4); a call with an argument too many drops it; a hook
//!   declared `int` without a `return` returns nothing (G5).
//! - The phase of a state stays raw in the scratch (G1): a phase is an enum with `of(word)`; a
//!   word outside it runs no arm (the originals' `switch` has no `default`). The setters take
//!   the enum: every call site passes a literal (O5).
//! - The setters store the phase after their calls (the order is the original's).

use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::conditions::on_material_e00;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::lifecycle::attach::ATTACH_EVENT_RELEASE;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateClass,
    StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{
    DetonatorBounds, DetonatorStates, answer_interrupt_later_hook, death_interrupt_hook,
    drone_interrupt_hook,
};
use crate::subsystems::progress::GameFlag;
use bt_core::math::scalar::{lerp, max_f32, remap_clamped};
use bt_core::time::countdown_step;
use bt_input::mapping::ControllerButton;
use bt_render::animation::ControllerTiming;
use bt_render::animation::controller::PlaybackType;

// ===================================================================== names

impl PlayerStateId {
    /// The Stony's death (4c-3's block for T3's states: P1-04).
    pub const STONY_DEATH: Self = Self(0xAB);
    /// The Stony's drone.
    pub const STONY_DRONE: Self = Self(0xAC);
    /// The Stony's fall.
    pub const STONY_FALL: Self = Self(0xAD);
    /// The Stony's jump.
    pub const STONY_JUMP: Self = Self(0xAE);
    /// The Stony's spin-out.
    pub const STONY_SPIN_OUT: Self = Self(0xAF);
    /// The Stony's knockback.
    pub const STONY_KNOCKBACK: Self = Self(0xB0);
    /// The Stony's rest.
    pub const STONY_REST: Self = Self(0xB1);
    /// The Stony's walk.
    pub const STONY_WALK: Self = Self(0xB2);
    /// The Stony's idle.
    pub const STONY_IDLE: Self = Self(0xB3);
    /// The Stony's dash.
    pub const STONY_DASH: Self = Self(0xB4);
}

/// The player's flag 0x20: an attack runs (the dash sets it; the beak barge's too).
const ATTACK_ACTIVE: PlayerFlagId = PlayerFlagId(0x20);
/// The attach event the kick sends: the ball's controller launches the ball.
const ATTACH_KICK: i32 = 1;
/// The jump's button (`bakey_pressed(player, 8)`).
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
/// The dash's button (`bakey_pressed(player, 9)`).
const DASH_BUTTON: ControllerButton = ControllerButton::B;
/// The kick's button (`bakey_newlyReleased(player, 1)`).
const KICK_BUTTON: ControllerButton = ControllerButton::Z;
/// The dash's hold timer (step timer 0).
const DASH_TIMER: StepTimerId = StepTimerId(0);
/// The kicked spin's timer (step timer 1).
const KICKED_TIMER: StepTimerId = StepTimerId(1);
/// How long the kicked spin lasts, in seconds.
const KICKED_DURATION: f32 = 3.0;
/// The animation of the dash.
const DASH_ANIMATION: i16 = 0x64;
/// The animation of the death.
const DEATH_ANIMATION: i16 = 0x33;
/// The animation of the jump and of the fall (and of the knockback).
const AIR_ANIMATION: i16 = 0x122;
/// The animation of the walk.
const WALK_ANIMATION: i32 = 0x62;
/// The animation of the idle and of the kicked spin.
const IDLE_ANIMATION: i32 = 0x63;
/// The distance above the floor (in units) at which the air states expect to land.
const LANDING_HEIGHT: i32 = 0x82;

// ================================================================== services

/// The services of other owners' code the Stony's states call (level 4), beside the detonator
/// family's traits: the game's progress flags, the attach event, the map's skip mask, the
/// voice, the footsteps, the death, the spin-out and the buttons' history.
pub trait StonyServices {
    /// `func_800DA298`. Whether a progress flag is set.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `_baattach_entrypoint_6`. Forwards an event (and two arguments) to the actor that drives
    /// the player; nothing when none does.
    fn send_attach_event(&mut self, player: PlayerSlot, event: i32, a: i32, b: i32);
    /// `func_80095A74`. Whether the player's collision skips the map's `b8` mask.
    fn skip_in_map_b8(&mut self, player: PlayerSlot, on: bool);
    /// `bakey_newlyReleased`. Whether the button went up since the last frame.
    fn button_just_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_func_80091940`. For how many frames the button spent in the state `states_ago`
    /// changes back.
    fn button_state_frames(
        &mut self,
        player: PlayerSlot,
        button: ControllerButton,
        states_ago: i32,
    ) -> i32;
    /// `func_8009DF18`. A sound on the voice source at a pitch and a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009D820`. One of two cries on the voice (the draw is the callee's).
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_800A2E18`. Refreshes the footsteps.
    fn refresh_footsteps(&mut self, player: PlayerSlot);
    /// `func_800A2CE8`. A step's sound at a frame of the animation.
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `_basudie_entrypoint_2`. Starts a death (speed, height, drop).
    fn start_death(&mut self, player: PlayerSlot, speed: f32, height: f32, drop: f32);
    /// `_basudie_entrypoint_5`. A frame of a death.
    fn update_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_6`. The end of a death state.
    fn leave_death(&mut self, player: PlayerSlot);
    /// `_baspin_entrypoint_2`. Starts the spin-out (animation, duration, two modes).
    fn start_spin_out(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        mode: i32,
        option: i32,
    );
    /// `_baspin_entrypoint_1`. Ends the spin-out.
    fn end_spin_out(&mut self, player: PlayerSlot);
    /// `_baspin_entrypoint_3`. The spin-out's step (2 when it is over).
    fn spin_out_step(&mut self, player: PlayerSlot) -> i32;
    /// `_badust_entrypoint_12` (`Player::set_dust_mode`). Sets the dust's mode (1 off, 2 the trail).
    fn set_dust_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A02DC`. The state the player's flags ask for instead of `next`.
    fn state_from_flags(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
}

/// The family's bounds (T8): the detonator family's services and the Stony's own.
pub trait StonyBounds: DetonatorBounds + StonyServices {}

impl<W> StonyBounds for W where W: DetonatorBounds + StonyServices {}

// ================================================================ the scratch

/// T2. The phase word (+0x15C): the dash's, the death's, the fall's and the jump's phase.
fn phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// T2. Stores the phase word.
fn set_phase(scratch: &mut StateScratch, phase: u32) {
    scratch.words[0] = phase;
}

/// T3. The first scratch float (+0x16C): the dash's and the death's speed.
fn speed(scratch: &StateScratch) -> f32 {
    scratch.floats[0]
}

/// T3. Stores the first scratch float.
fn set_speed(scratch: &mut StateScratch, speed: f32) {
    scratch.floats[0] = speed;
}

/// T4 \[G1\]. The dash's phases (`func_80800194_bsstonehead`'s argument and the word).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum StonyDashPhase {
    /// 0: over (the exit's call).
    Ended = 0,
    /// 1: the charge starts.
    Start = 1,
    /// 2: the charge holds.
    Hold = 2,
    /// 3: the speed dies down.
    SlowDown = 3,
}

impl StonyDashPhase {
    /// The phase of the scratch word.
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Ended),
            1 => Some(Self::Start),
            2 => Some(Self::Hold),
            3 => Some(Self::SlowDown),
            _ => None,
        }
    }
}

/// T5 \[G1\]. The death's phases (`func_808005F0_bsstonehead`): knocked away, landed, sliding out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum StonyDeathPhase {
    /// 1: thrown away.
    KnockedAway = 1,
    /// 2: landed.
    Landed = 2,
    /// 3: sliding out.
    SlidingOut = 3,
}

impl StonyDeathPhase {
    /// The phase of the scratch word.
    pub fn of(word: u32) -> Option<Self> {
        match word {
            1 => Some(Self::KnockedAway),
            2 => Some(Self::Landed),
            3 => Some(Self::SlidingOut),
            _ => None,
        }
    }
}

/// T6 \[G1\]. The fall's phases (`func_808008CC_bsstonehead`); 0 is the exit's call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum StonyFallPhase {
    /// 0: over (the exit's call).
    Ended = 0,
    /// 1: falling.
    Falling = 1,
    /// 2: landing.
    Landing = 2,
    /// 3: landed.
    Landed = 3,
}

impl StonyFallPhase {
    /// The phase of the scratch word.
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Ended),
            1 => Some(Self::Falling),
            2 => Some(Self::Landing),
            3 => Some(Self::Landed),
            _ => None,
        }
    }
}

/// T7 \[G1\]. The jump's phases (`func_80800B38_bsstonehead`); 0 is the exit's call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum StonyJumpPhase {
    /// 0: over (the exit's call).
    Ended = 0,
    /// 1: rising.
    Rising = 1,
    /// 2: hanging in the air.
    Hanging = 2,
    /// 3: landing.
    Landing = 3,
    /// 4: landed.
    Landed = 4,
}

impl StonyJumpPhase {
    /// The phase of the scratch word.
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Ended),
            1 => Some(Self::Rising),
            2 => Some(Self::Hanging),
            3 => Some(Self::Landing),
            4 => Some(Self::Landed),
            _ => None,
        }
    }
}

// =================================================================== session

/// Leaves the family (`func_80800000_bsstonehead`; every exit hook but the dash's and the
/// death's): unless the next state is of the class too, the egg option, the collision size, the
/// shadow and the map's skip mask are put back.
#[doc(alias = "func_80800000_bsstonehead")]
pub fn leave_stony_session<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .next_is(&world.players().state_table, StateClass::STONY)
    {
        return;
    }
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.collision.reset_size();
    block.model.set_shadow_scale(1.0);
    world.skip_in_map_b8(player, false);
}

/// Enters the family (`func_80800060_bsstonehead`; every enter hook): unless the previous state is
/// of the class too, the collision size, the shadow, the egg option and the map's skip mask are
/// set.
#[doc(alias = "func_80800060_bsstonehead")]
pub fn enter_stony_session<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .previous_is(&world.players().state_table, StateClass::STONY)
    {
        return;
    }
    let block = world.player_mut(player);
    block.collision.set_size(65.0, 35.0);
    block.model.set_shadow_scale(f32::from_bits(0x3F66_6600));
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    world.skip_in_map_b8(player, true);
}

// ==================================================================== helpers

/// Sets the target speed from the stick (`func_808000CC_bsstonehead`): the zone's position between
/// 30 and the top speed, which is 250 while an actor drives the player, 80 on the floor material
/// 0xE00 when stable and 400 else; 0 in the dead zone.
#[doc(alias = "func_808000CC_bsstonehead")]
pub fn apply_stick_speed<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).stick.zone_position();
    let max_speed = if world.player(player).attach.is_attached() {
        250.0
    } else if on_material_e00(world, player) && world.player(player).is_stable() {
        80.0
    } else {
        400.0
    };
    let block = world.player_mut(player);
    if block.stick.zone() == StickZone::Dead {
        block.physics.set_target_speed(0.0);
    } else {
        block
            .physics
            .set_target_speed(lerp(position, 30.0, max_speed));
    }
}

/// Starts a phase of the dash (`func_80800194_bsstonehead`): from the idle word 0 the session is
/// entered first; the start charges (the voice, the attack flag, the animation), the hold and the
/// slow-down stretch the animation, the end puts the flag and the session back.
#[doc(alias = "func_80800194_bsstonehead")]
pub fn set_dash_phase<W: StonyBounds>(world: &mut W, player: PlayerSlot, new: StonyDashPhase) {
    if phase(&world.player(player).scratch) == 0 {
        enter_stony_session(world, player);
    }
    set_phase(&mut world.player_mut(player).scratch, new as u32);
    match new {
        StonyDashPhase::Start => {
            let charge = if on_material_e00(world, player) && world.player(player).is_stable() {
                150.0
            } else {
                600.0
            };
            set_speed(&mut world.player_mut(player).scratch, charge);
            world.play_effect_with_volume(player, 0x5A7, 1.4, 22000);
            let block = world.player_mut(player);
            block.flags.set(ATTACK_ACTIVE);
            block.step_timers.set(DASH_TIMER, 0.01);
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(3),
            );
            world.set_dust_mode(player, 2);
            let settings = *world.animation_settings();
            let block = world.player_mut(player);
            let ideal = block.yaw.ideal();
            block.physics.set_target_yaw(ideal);
            let charge = speed(&block.scratch);
            block.physics.set_target_speed(charge);
            let yaw = block.yaw.ideal();
            let target = block.physics.target_speed();
            block.physics.set_horizontal_velocity(yaw, target);
            let controller = block.animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(DASH_ANIMATION);
            controller.set_duration(1.0);
            controller.set_subrange(0.0, 0.26);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
        }
        StonyDashPhase::Hold => {
            let block = world.player_mut(player);
            block.animation.controller_mut().set_duration(5.0);
            block.animation.set_end(0.3078);
        }
        StonyDashPhase::SlowDown => {
            world.set_dust_mode(player, 1);
            let block = world.player_mut(player);
            block.flags.clear(ATTACK_ACTIVE);
            block.animation.controller_mut().set_duration(1.0);
            block.animation.set_end(1.0);
        }
        StonyDashPhase::Ended => {
            world.set_dust_mode(player, 1);
            world.player_mut(player).flags.clear(ATTACK_ACTIVE);
            leave_stony_session(world, player);
        }
    }
}

/// Whether the jump is asked for (`func_808003B8_bsstonehead`): the jump button went down and the
/// kickball minigame does not forbid the jump (the flag is read only when the button went down).
#[doc(alias = "func_808003B8_bsstonehead")]
pub fn jump_requested<W: StonyBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.button_pressed(player, JUMP_BUTTON) && !world.progress_flag(GameFlag::KICKBALL_NO_JUMP)
}

/// The state the ground states go on to (`func_808003F4_bsstonehead`): the first-person look, the
/// walk when the stick is out of the dead zone, the jump; `next` when none asks.
#[doc(alias = "func_808003F4_bsstonehead")]
pub fn ground_next_state<W: StonyBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut state = next;
    if world.first_person_requested(player) {
        state = world.request_drone(player, DroneRequest::Look);
    }
    if world.player(player).stick.zone() != StickZone::Dead {
        state = PlayerStateId::STONY_WALK;
    }
    if jump_requested(world, player) {
        state = PlayerStateId::STONY_JUMP;
    }
    state
}

/// The kick (the walk's and the idle's update): when Z went up, the ball's controller gets the
/// attach event 1 with the frames Z spent in its state before.
fn kick_ball_on_release<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    if world.button_just_released(player, KICK_BUTTON) {
        let frames = world.button_state_frames(player, KICK_BUTTON, 1);
        world.send_attach_event(player, ATTACH_KICK, frames, 0);
    }
}

// ================================================================ interrupts

/// The interrupt hook of most states (`func_80099B94`, the table's entry): the answer a state
/// gives.
pub fn answer_interrupt_hook<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::answer_interrupt(world, player);
}

/// The state table's four hooks of a state, as the getters hand them out (script 0 exit, 1 enter,
/// 2 update, 3 interrupt).
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    Some(match script {
        StateScript::Exit => exit,
        StateScript::Enter => enter,
        StateScript::Update => update,
        StateScript::Interrupt => interrupt,
    })
}

// ===================================================================== dash (0xB4)

/// The dash's exit (`bsstonehead_entrypoint_0`): the dash ends.
#[doc(alias = "bsstonehead_entrypoint_0")]
pub fn dash_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    set_dash_phase(world, player, StonyDashPhase::Ended);
}

/// The dash's enter (`bsstonehead_entrypoint_1`): the word starts at 0 (so that the start enters
/// the session), then the charge starts.
#[doc(alias = "bsstonehead_entrypoint_1")]
pub fn dash_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    set_phase(&mut world.player_mut(player).scratch, 0);
    set_dash_phase(world, player, StonyDashPhase::Start);
}

/// The dash's update (`bsstonehead_entrypoint_2`): the charge's animation runs out, the speed
/// then drops by 80 each time the hold timer is up until it is under 200, and the slow-down
/// ends in the idle (or in the ground states' choice once the animation is past 0.8).
#[doc(alias = "bsstonehead_entrypoint_2")]
pub fn dash_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match StonyDashPhase::of(phase(&world.player(player).scratch)) {
        Some(StonyDashPhase::Start) => {
            if world.player(player).animation.is_stopped() {
                set_dash_phase(world, player, StonyDashPhase::Hold);
            }
        }
        Some(StonyDashPhase::Hold) => {
            let frame_time = ControllerTiming::frame_delta(world);
            let block = world.player_mut(player);
            block.step_timers.count_down(DASH_TIMER, frame_time);
            if block.step_timers.is_zero(DASH_TIMER) {
                let slower = speed(&block.scratch) - 80.0;
                set_speed(&mut block.scratch, slower);
                block.physics.set_target_speed(slower);
                if slower < 200.0 {
                    set_dash_phase(world, player, StonyDashPhase::SlowDown);
                }
            }
        }
        Some(StonyDashPhase::SlowDown) => {
            let block = world.player_mut(player);
            countdown_step(&mut block.scratch.floats[0], 0.8);
            if block.animation.is_stopped() {
                next = PlayerStateId::STONY_IDLE;
            }
            if block.animation.timer() > 0.8 {
                next = ground_next_state(world, player, next);
            }
        }
        Some(StonyDashPhase::Ended) | None => {}
    }
    DetonatorStates::set_state(world, player, next);
}

/// The dash's row of the state table (`bsstonehead_entrypoint_3`).
#[doc(alias = "bsstonehead_entrypoint_3")]
pub fn dash_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        dash_exit,
        dash_enter,
        dash_update,
        answer_interrupt_hook,
    )
}

// =================================================================== death (0xAB)

/// Starts a phase of the death (`func_808005F0_bsstonehead`): the knock-away starts the death with
/// its speed, the animation and the cry; the landing runs the animation out with two sounds; the
/// word is stored after the calls.
#[doc(alias = "func_808005F0_bsstonehead")]
pub fn set_death_phase<W: StonyBounds>(world: &mut W, player: PlayerSlot, new: StonyDeathPhase) {
    match new {
        StonyDeathPhase::KnockedAway => {
            let settings = *world.animation_settings();
            set_speed(&mut world.player_mut(player).scratch, 250.0);
            world.start_death(player, 250.0, 420.0, -1200.0);
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_smooth_transition(false);
            controller.set_animation_index(DEATH_ANIMATION);
            controller.set_subrange(0.0, 0.46);
            controller.set_duration(2.5);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            world.play_random_cry(player, 1.8);
        }
        StonyDeathPhase::Landed => {
            world.player_mut(player).animation.set_end(1.0);
            world.play_effect_with_volume(player, 0x417, 0.8, 0x4650);
            world.play_voice_with_volume(player, 0x428, 1.8, 0x4650);
        }
        StonyDeathPhase::SlidingOut => {}
    }
    set_phase(&mut world.player_mut(player).scratch, new as u32);
}

/// The death's enter (`bsstonehead_entrypoint_4`): the session, then the knock-away.
#[doc(alias = "bsstonehead_entrypoint_4")]
pub fn death_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    set_phase(&mut world.player_mut(player).scratch, 0);
    set_death_phase(world, player, StonyDeathPhase::KnockedAway);
}

/// The death's update (`bsstonehead_entrypoint_5`): the death's frame, the speed as the target,
/// then the phases: landed once stable, sliding out, the speed dying down by 10 a frame. The
/// call of the state change is made with `NONE` and does nothing.
#[doc(alias = "bsstonehead_entrypoint_5")]
pub fn death_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    world.update_death(player);
    let current = speed(&world.player(player).scratch);
    world.player_mut(player).physics.set_target_speed(current);
    match StonyDeathPhase::of(phase(&world.player(player).scratch)) {
        Some(StonyDeathPhase::KnockedAway) => {
            if world.player(player).is_stable() {
                set_death_phase(world, player, StonyDeathPhase::Landed);
            }
        }
        Some(StonyDeathPhase::Landed) => {
            set_death_phase(world, player, StonyDeathPhase::SlidingOut);
        }
        Some(StonyDeathPhase::SlidingOut) => {
            let scratch = &mut world.player_mut(player).scratch;
            if speed(scratch) > 0.0 {
                let slower = max_f32(0.0, speed(scratch) - 10.0);
                set_speed(scratch, slower);
            }
        }
        None => {}
    }
    world.set_state(player, PlayerStateId::NONE);
}

/// The death's exit (`bsstonehead_entrypoint_6`).
#[doc(alias = "bsstonehead_entrypoint_6")]
pub fn death_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_death(player);
}

/// The death's row of the state table (`bsstonehead_entrypoint_7`).
#[doc(alias = "bsstonehead_entrypoint_7")]
pub fn death_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        death_exit,
        death_enter,
        death_update,
        death_interrupt_hook,
    )
}

// =================================================================== drone (0xAC)

/// The drone's enter (`bsstonehead_entrypoint_8`): the session, then the drone's.
#[doc(alias = "bsstonehead_entrypoint_8")]
pub fn drone_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    DetonatorStates::drone_enter(world, player);
}

/// The drone's update (`bsstonehead_entrypoint_9`).
#[doc(alias = "bsstonehead_entrypoint_9")]
pub fn drone_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_update(world, player);
}

/// The drone's exit (`bsstonehead_entrypoint_10`): the session is left, then the drone's.
#[doc(alias = "bsstonehead_entrypoint_10")]
pub fn drone_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    leave_stony_session(world, player);
    DetonatorStates::drone_exit(world, player);
}

/// The drone's row of the state table (`bsstonehead_entrypoint_11`).
#[doc(alias = "bsstonehead_entrypoint_11")]
pub fn drone_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_interrupt_hook,
    )
}

// =================================================================== fall (0xAD)

/// Starts a phase of the fall (`func_808008CC_bsstonehead`): the fall plays the air animation's
/// first stretch, the landing runs it out, the landed one refreshes the footsteps and stops; the
/// word is stored after.
#[doc(alias = "func_808008CC_bsstonehead")]
pub fn set_fall_phase<W: StonyBounds>(world: &mut W, player: PlayerSlot, new: StonyFallPhase) {
    match new {
        StonyFallPhase::Ended => {}
        StonyFallPhase::Falling => {
            let settings = *world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(AIR_ANIMATION);
            controller.set_start(0.6364);
            controller.set_subrange(0.6364, 0.7576);
            controller.set_duration(4.0);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(6),
            );
        }
        StonyFallPhase::Landing => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(1.0, 0.8);
        }
        StonyFallPhase::Landed => {
            world.refresh_footsteps(player);
            world.player_mut(player).physics.set_target_speed(0.0);
        }
    }
    set_phase(&mut world.player_mut(player).scratch, new as u32);
}

/// The fall's exit (`bsstonehead_entrypoint_12`): the fall ends, the session is left.
#[doc(alias = "bsstonehead_entrypoint_12")]
pub fn fall_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    set_fall_phase(world, player, StonyFallPhase::Ended);
    leave_stony_session(world, player);
}

/// The fall's enter (`bsstonehead_entrypoint_13`): the session, then the falling.
#[doc(alias = "bsstonehead_entrypoint_13")]
pub fn fall_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    set_phase(&mut world.player_mut(player).scratch, 1);
    set_fall_phase(world, player, StonyFallPhase::Falling);
}

/// The fall's update (`bsstonehead_entrypoint_14`): the landing is awaited, then the animation's
/// end; a stable player goes on to the ground states' choice.
#[doc(alias = "bsstonehead_entrypoint_14")]
pub fn fall_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_stick_speed(world, player);
    world.align_to_floor(player);
    match StonyFallPhase::of(phase(&world.player(player).scratch)) {
        Some(StonyFallPhase::Falling) => {
            if world.about_to_land(player, LANDING_HEIGHT) {
                set_fall_phase(world, player, StonyFallPhase::Landing);
            }
        }
        Some(StonyFallPhase::Landing) => {
            if world.player(player).is_stable() {
                set_fall_phase(world, player, StonyFallPhase::Landed);
            }
        }
        Some(StonyFallPhase::Landed) => {
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::STONY_IDLE;
            }
        }
        Some(StonyFallPhase::Ended) | None => {}
    }
    if world.player(player).is_stable() {
        next = ground_next_state(world, player, next);
    }
    DetonatorStates::set_state(world, player, next);
}

/// The fall's row of the state table (`bsstonehead_entrypoint_15`).
#[doc(alias = "bsstonehead_entrypoint_15")]
pub fn fall_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fall_exit,
        fall_enter,
        fall_update,
        answer_interrupt_hook,
    )
}

// =================================================================== jump (0xAE)

/// Starts a phase of the jump (`func_80800B38_bsstonehead`): the end stops and puts the gravity
/// back; the rise lets go of the attach, plays the animation, aims along the stick and launches
/// (576 up, gravity -1200, the hop's sound); the two later phases stretch the animation, the last
/// refreshes the footsteps; the word is stored after.
#[doc(alias = "func_80800B38_bsstonehead")]
pub fn set_jump_phase<W: StonyBounds>(world: &mut W, player: PlayerSlot, new: StonyJumpPhase) {
    match new {
        StonyJumpPhase::Ended => {
            world.player_mut(player).physics.set_target_speed(0.0);
            world.reset_gravity(player);
        }
        StonyJumpPhase::Rising => {
            let settings = *world.animation_settings();
            world.send_attach_event(player, ATTACH_EVENT_RELEASE, 0, 0);
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(AIR_ANIMATION);
            controller.set_duration(0.8);
            controller.set_subrange(0.0, 0.6364);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(6),
            );
            if world.player(player).stick.distance() != 0.0 {
                let angle = world.stick_angle_in_view(player);
                world.player_mut(player).yaw.set_ideal(angle);
            }
            let block = world.player_mut(player);
            let ideal = block.yaw.ideal();
            block.physics.set_target_yaw(ideal);
            apply_stick_speed(world, player);
            let block = world.player_mut(player);
            let yaw = block.yaw.ideal();
            let target = block.physics.target_speed();
            block.physics.set_horizontal_velocity(yaw, target);
            block.physics.set_vertical_velocity(576.0);
            block.physics.set_gravity(-1200.0);
            world.play_hop_cycle(player, 1.35, 1.45);
        }
        StonyJumpPhase::Hanging => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.7576, 4.0);
        }
        StonyJumpPhase::Landing => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(1.0, 0.8);
        }
        StonyJumpPhase::Landed => world.refresh_footsteps(player),
    }
    set_phase(&mut world.player_mut(player).scratch, new as u32);
}

/// The jump's exit (`bsstonehead_entrypoint_16`): the jump ends (the gravity returns), the session
/// is left.
#[doc(alias = "bsstonehead_entrypoint_16")]
pub fn jump_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    set_jump_phase(world, player, StonyJumpPhase::Ended);
    leave_stony_session(world, player);
}

/// The jump's enter (`bsstonehead_entrypoint_17`): the session, then the rise.
#[doc(alias = "bsstonehead_entrypoint_17")]
pub fn jump_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    set_phase(&mut world.player_mut(player).scratch, 0);
    set_jump_phase(world, player, StonyJumpPhase::Rising);
}

/// The jump's update (`bsstonehead_entrypoint_18`): the release of the jump button while rising
/// puts the gravity back; the phases follow the landing; a stable player goes on to the ground
/// states' choice.
#[doc(alias = "bsstonehead_entrypoint_18")]
pub fn jump_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_stick_speed(world, player);
    if world.button_released(player, JUMP_BUTTON)
        && world.player(player).physics.vertical_velocity() > 0.0
    {
        world.reset_gravity(player);
    }
    match StonyJumpPhase::of(phase(&world.player(player).scratch)) {
        Some(StonyJumpPhase::Rising) => {
            if world.about_to_land(player, LANDING_HEIGHT) {
                set_jump_phase(world, player, StonyJumpPhase::Landing);
            } else if world.player(player).animation.is_stopped() {
                set_jump_phase(world, player, StonyJumpPhase::Hanging);
            }
        }
        Some(StonyJumpPhase::Hanging) => {
            if world.about_to_land(player, LANDING_HEIGHT) {
                set_jump_phase(world, player, StonyJumpPhase::Landing);
            }
        }
        Some(StonyJumpPhase::Landing) => {
            world.align_to_floor(player);
            if world.player(player).is_stable() {
                set_jump_phase(world, player, StonyJumpPhase::Landed);
            }
        }
        Some(StonyJumpPhase::Landed) => {
            world.align_to_floor(player);
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::STONY_IDLE;
            }
        }
        Some(StonyJumpPhase::Ended) | None => {}
    }
    if world.player(player).is_stable() {
        next = ground_next_state(world, player, next);
    }
    DetonatorStates::set_state(world, player, next);
}

/// The jump's row of the state table (`bsstonehead_entrypoint_19`).
#[doc(alias = "bsstonehead_entrypoint_19")]
pub fn jump_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jump_exit,
        jump_enter,
        jump_update,
        answer_interrupt_hook,
    )
}

// =================================================================== walk (0xB2)

/// The walk's enter (`bsstonehead_entrypoint_20`): the session, the looped animation (from 0.4),
/// the modes, the speed range of the stride and the idle blink.
#[doc(alias = "bsstonehead_entrypoint_20")]
pub fn walk_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    let settings = *world.animation_settings();
    let animation = &mut world.player_mut(player).animation;
    animation.play_loop_smooth_from(&settings, WALK_ANIMATION, 0.8, 0.4);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world
        .player_mut(player)
        .animation
        .set_speed_range(30.0, 400.0, 1.0, 0.45);
    world.start_idle_blink(player);
}

/// The walk's update (`bsstonehead_entrypoint_21`): the footsteps at two frames, then the state
/// the stick, the slide, the fall, the jump or the dash asks for (a later test wins), then the
/// kick.
#[doc(alias = "bsstonehead_entrypoint_21")]
pub fn walk_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    apply_stick_speed(world, player);
    world.step_at_frame(player, 0.1, 4);
    world.step_at_frame(player, 0.6, 3);
    let block = world.player(player);
    if block.stick.zone() == StickZone::Dead && block.physics.slower_than(1.0) {
        next = PlayerStateId::STONY_IDLE;
    }
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::STONY_FALL;
    }
    if jump_requested(world, player) {
        next = PlayerStateId::STONY_JUMP;
    }
    if world.button_pressed(player, DASH_BUTTON) {
        next = PlayerStateId::STONY_DASH;
    }
    kick_ball_on_release(world, player);
    DetonatorStates::set_state(world, player, next);
}

/// The walk's exit (`bsstonehead_entrypoint_22`): the session is left, the blink stops.
#[doc(alias = "bsstonehead_entrypoint_22")]
pub fn walk_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    leave_stony_session(world, player);
    world.stop_blink(player);
}

/// The walk's row of the state table (`bsstonehead_entrypoint_23`).
#[doc(alias = "bsstonehead_entrypoint_23")]
pub fn walk_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        walk_exit,
        walk_enter,
        walk_update,
        answer_interrupt_hook,
    )
}

// ============================================================== spin-out (0xAF)

/// The spin-out's exit (`bsstonehead_entrypoint_24`): the spin-out ends, the session is left.
#[doc(alias = "bsstonehead_entrypoint_24")]
pub fn spin_out_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    world.end_spin_out(player);
    leave_stony_session(world, player);
}

/// The spin-out's enter (`bsstonehead_entrypoint_25`): the session, the attach is let go, the
/// spin-out starts (animation 99, 1.8 seconds, modes 2 and 0).
#[doc(alias = "bsstonehead_entrypoint_25")]
pub fn spin_out_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    world.send_attach_event(player, ATTACH_EVENT_RELEASE, 0, 0);
    world.start_spin_out(player, 99, 1.8, 2, 0);
}

/// The spin-out's update (`bsstonehead_entrypoint_26`): the spin-out's step ends in the idle.
#[doc(alias = "bsstonehead_entrypoint_26")]
pub fn spin_out_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.spin_out_step(player) == 2 {
        next = PlayerStateId::STONY_IDLE;
    }
    DetonatorStates::set_state(world, player, next);
}

/// The spin-out's row of the state table (`bsstonehead_entrypoint_27`); its interrupt hook is
/// `func_80099AA8`.
#[doc(alias = "bsstonehead_entrypoint_27")]
pub fn spin_out_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        spin_out_exit,
        spin_out_enter,
        spin_out_update,
        answer_interrupt_later_hook,
    )
}

// ============================================================== knockback (0xB0)

/// The knockback's exit (`bsstonehead_entrypoint_28`): the knockback ends, the session is left.
#[doc(alias = "bsstonehead_entrypoint_28")]
pub fn knockback_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_stony_session(world, player);
}

/// The knockback's enter (`bsstonehead_entrypoint_29`): the session, the attach is let go, the
/// knockback of mode 2 starts with its animation.
#[doc(alias = "bsstonehead_entrypoint_29")]
pub fn knockback_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    world.send_attach_event(player, ATTACH_EVENT_RELEASE, 0, 0);
    world.start_knockback(player, 2);
    world.play_knockback_animation(player, i32::from(AIR_ANIMATION), 0.7518);
}

/// The knockback's update (`bsstonehead_entrypoint_30`): while the player is thrown into the air
/// the stick steers; when the knockback is over, the idle.
#[doc(alias = "bsstonehead_entrypoint_30")]
pub fn knockback_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.knocked_into_air(player) {
        apply_stick_speed(world, player);
    }
    if world.knockback_done(player) {
        next = PlayerStateId::STONY_IDLE;
    }
    DetonatorStates::set_state(world, player, next);
}

/// The knockback's row of the state table (`bsstonehead_entrypoint_31`).
#[doc(alias = "bsstonehead_entrypoint_31")]
pub fn knockback_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit,
        knockback_enter,
        knockback_update,
        answer_interrupt_hook,
    )
}

// =================================================================== rest (0xB1)

/// The rest's exit (`bsstonehead_entrypoint_32`): the rest's leave, the session is left.
#[doc(alias = "bsstonehead_entrypoint_32")]
pub fn rest_exit<W: StonyBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_stony_session(world, player);
}

/// The rest's enter (`bsstonehead_entrypoint_33`): the session, then the rest's.
#[doc(alias = "bsstonehead_entrypoint_33")]
pub fn rest_enter<W: StonyBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    enter_rest(world, player);
}

/// The rest's update (`bsstonehead_entrypoint_34`): when the rest is over, the state after it.
#[doc(alias = "bsstonehead_entrypoint_34")]
pub fn rest_update<W: StonyBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    DetonatorStates::set_state(world, player, next);
}

/// The rest's row of the state table (`bsstonehead_entrypoint_35`).
#[doc(alias = "bsstonehead_entrypoint_35")]
pub fn rest_hook<W: StonyBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit,
        rest_enter,
        rest_update,
        answer_interrupt_hook,
    )
}

// ================================================================= kicked (0xB5)

/// The kicked spin's exit (`bsstonehead_entrypoint_36`): the session is left.
#[doc(alias = "bsstonehead_entrypoint_36")]
pub fn kicked_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    leave_stony_session(world, player);
}

/// The kicked spin's enter (`bsstonehead_entrypoint_37`): the session, the looped animation, the
/// modes, the stop and the spin's three seconds.
#[doc(alias = "bsstonehead_entrypoint_37")]
pub fn kicked_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, IDLE_ANIMATION, 6.1);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(3),
    );
    let block = world.player_mut(player);
    block.physics.set_target_speed(0.0);
    block.step_timers.set(KICKED_TIMER, KICKED_DURATION);
}

/// The kicked spin's update (`bsstonehead_entrypoint_38`): the player turns between 30 and 800
/// degrees a second, faster the more of the three seconds are left; when they are over, the idle.
#[doc(alias = "bsstonehead_entrypoint_38")]
pub fn kicked_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let left = world.player(player).step_timers.get(KICKED_TIMER);
    let spin_speed = remap_clamped(left, 0.0, KICKED_DURATION, 30.0, 800.0);
    let frame_time = ControllerTiming::frame_delta(world);
    let block = world.player_mut(player);
    let turned = block.yaw.ideal() + frame_time * spin_speed;
    block.yaw.set_ideal(turned);
    block.yaw.apply_ideal();
    let frame_time = ControllerTiming::frame_delta(world);
    if world
        .player_mut(player)
        .step_timers
        .count_down(KICKED_TIMER, frame_time)
    {
        next = PlayerStateId::STONY_IDLE;
    }
    DetonatorStates::set_state(world, player, next);
}

/// The kicked spin's row of the state table (`bsstonehead_entrypoint_39`).
#[doc(alias = "bsstonehead_entrypoint_39")]
pub fn kicked_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        kicked_exit,
        kicked_enter,
        kicked_update,
        answer_interrupt_hook,
    )
}

// =================================================================== idle (0xB3)

/// The idle's exit (`bsstonehead_entrypoint_40`): the session is left, the blink stops.
#[doc(alias = "bsstonehead_entrypoint_40")]
pub fn idle_exit<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    leave_stony_session(world, player);
    world.stop_blink(player);
}

/// The idle's enter (`bsstonehead_entrypoint_41`): the session, the looped animation, the modes,
/// the stop and the idle blink.
#[doc(alias = "bsstonehead_entrypoint_41")]
pub fn idle_enter<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    enter_stony_session(world, player);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, IDLE_ANIMATION, 6.1);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    world.start_idle_blink(player);
}

/// The idle's update (`bsstonehead_entrypoint_42`): a long fall, the ground states' choice, the
/// slide, the dash, the kick and the first-person look (a later test wins); the state the player's
/// flags ask for has the last word.
#[doc(alias = "bsstonehead_entrypoint_42")]
pub fn idle_update<W: StonyBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).is_falling_far() {
        next = PlayerStateId::STONY_FALL;
    }
    next = ground_next_state(world, player, next);
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.button_pressed(player, DASH_BUTTON) {
        next = PlayerStateId::STONY_DASH;
    }
    kick_ball_on_release(world, player);
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    let state = world.state_from_flags(player, next);
    world.set_state(player, state);
}

/// The idle's row of the state table (`bsstonehead_entrypoint_43`).
#[doc(alias = "bsstonehead_entrypoint_43")]
pub fn idle_hook<W: StonyBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        idle_exit,
        idle_enter,
        idle_update,
        answer_interrupt_hook,
    )
}

#[cfg(test)]
mod hook_tests;

#[cfg(test)]
mod tests {
    use super::{
        PlayerStateId, StonyDashPhase, StonyDeathPhase, StonyFallPhase, StonyJumpPhase, phase,
        set_phase, set_speed, speed,
    };
    use crate::actors::player::state_machine::StateScratch;

    #[test]
    fn the_dash_phases_are_the_words_0_to_3() {
        let phases = [
            (0, StonyDashPhase::Ended),
            (1, StonyDashPhase::Start),
            (2, StonyDashPhase::Hold),
            (3, StonyDashPhase::SlowDown),
        ];
        for (word, expected) in phases {
            assert_eq!(StonyDashPhase::of(word), Some(expected));
            assert_eq!(expected as u32, word);
        }
        assert_eq!(StonyDashPhase::of(4), None);
        assert_eq!(StonyDashPhase::of(7), None);
    }

    #[test]
    fn the_death_phases_are_the_words_1_to_3() {
        let phases = [
            (1, StonyDeathPhase::KnockedAway),
            (2, StonyDeathPhase::Landed),
            (3, StonyDeathPhase::SlidingOut),
        ];
        for (word, expected) in phases {
            assert_eq!(StonyDeathPhase::of(word), Some(expected));
            assert_eq!(expected as u32, word);
        }
        assert_eq!(StonyDeathPhase::of(0), None);
        assert_eq!(StonyDeathPhase::of(4), None);
    }

    #[test]
    fn the_fall_phases_are_the_words_0_to_3() {
        let phases = [
            (0, StonyFallPhase::Ended),
            (1, StonyFallPhase::Falling),
            (2, StonyFallPhase::Landing),
            (3, StonyFallPhase::Landed),
        ];
        for (word, expected) in phases {
            assert_eq!(StonyFallPhase::of(word), Some(expected));
            assert_eq!(expected as u32, word);
        }
        assert_eq!(StonyFallPhase::of(4), None);
    }

    #[test]
    fn the_jump_phases_are_the_words_0_to_4() {
        let phases = [
            (0, StonyJumpPhase::Ended),
            (1, StonyJumpPhase::Rising),
            (2, StonyJumpPhase::Hanging),
            (3, StonyJumpPhase::Landing),
            (4, StonyJumpPhase::Landed),
        ];
        for (word, expected) in phases {
            assert_eq!(StonyJumpPhase::of(word), Some(expected));
            assert_eq!(expected as u32, word);
        }
        assert_eq!(StonyJumpPhase::of(5), None);
        assert_eq!(StonyJumpPhase::of(7), None);
    }

    #[test]
    fn the_phase_and_the_speed_are_the_first_word_and_float() {
        let mut scratch = StateScratch::default();
        set_phase(&mut scratch, 3);
        set_speed(&mut scratch, 150.0);
        assert_eq!(scratch.words, [3, 0, 0, 0]);
        assert_eq!(scratch.floats, [150.0, 0.0, 0.0]);
        assert_eq!((phase(&scratch), speed(&scratch)), (3, 150.0));
    }

    #[test]
    fn the_states_are_the_ids_0xab_to_0xb5() {
        let ids = [
            (PlayerStateId::STONY_DEATH, 0xAB),
            (PlayerStateId::STONY_DRONE, 0xAC),
            (PlayerStateId::STONY_FALL, 0xAD),
            (PlayerStateId::STONY_JUMP, 0xAE),
            (PlayerStateId::STONY_SPIN_OUT, 0xAF),
            (PlayerStateId::STONY_KNOCKBACK, 0xB0),
            (PlayerStateId::STONY_REST, 0xB1),
            (PlayerStateId::STONY_WALK, 0xB2),
            (PlayerStateId::STONY_IDLE, 0xB3),
            (PlayerStateId::STONY_DASH, 0xB4),
            (PlayerStateId::STONY_KICKED, 0xB5),
        ];
        for (state, id) in ids {
            assert_eq!(state, PlayerStateId(id));
        }
    }
}
