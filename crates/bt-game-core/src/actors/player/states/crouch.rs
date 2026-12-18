//! `actors::player::states::crouch` (TU `bs/crouch.c`, overlay `bscrouch`): the pair's crouch (Z
//! held, state 0x07): the slide to a stop, the fidgets, the turn in place, and the crouch's move
//! table that every crouching state asks ([`crouch_next_state`]). Kazooie's crouch
//! ([`kazooie::crouch`](super::kazooie::crouch)) is a copy with her own animations, session and
//! move table; the two share the helpers below through [`Rider`] (plan T1, F1 to F7).
//!
//! Equivalence decisions:
//! - The crouch's phase is word 0 of the scratch ([`CrouchPhase`], plan T4: the word stays raw and a
//!   word beside the five takes no arm, as the original's `switch` has no default); the speed at
//!   entry is float 0 of the scratch.
//! - The animation helpers `func_80800000`, `_34`, `_68`, `_B4` and `_FC` of the pair and of Kazooie
//!   are copies that differ in the animations and in one duration: one function each with the
//!   [`Rider`] choosing, every original's name an alias.
//! - `func_808000FC`'s result is unused (`int` without `return`, a decompilation artefact (D));
//!   the unused second parameter (the controller) is dropped. `func_808000B4` is handed the
//!   controller of the player's own animation block, so the port reads it from there.
//! - The two frames `func_808000FC` passes through K&R integer words are the floats 0.41 and 0.91.
//! - `bscrouch_entrypoint_4` (the move table, [`crouch_next_state`]) keeps the original's two
//!   branches (Banjo alone, then the pair together) and the order of every test; "the last that
//!   applies wins" is the order of the assignments, Banjo alone's C-button chain is an `else if`
//!   chain as in the original (the first that applies wins).
//! - Calls into other owners' code are services, one method per original callee ([`CrouchServices`],
//!   [`KazooieSessionServices`]), stubbed one by one in the verification; the player's own blocks
//!   are used directly.

use super::kazooie::{
    KazooieBounds, KazooieServices, hook_of, pressed, released, scratch_word, set_scratch_word,
};
use crate::actors::player::input::Intent;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::{signed_angle_difference, yaw_between_points, yaw_of_xz_vector};
use bt_core::math::scalar::{abs_f32, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The state ids of the crouch cluster that no other module names.
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// The pair's crouch (row 0x07).
    pub const CROUCH: PlayerStateId = PlayerStateId(0x07);
    /// The pair's idle.
    pub const IDLE: PlayerStateId = PlayerStateId(0x01);
    /// The pair's fall.
    pub const FALL: PlayerStateId = PlayerStateId(0x2F);
    /// The pair's rear egg (`bsbeggass`).
    pub const EGG_REAR: PlayerStateId = PlayerStateId(0x0A);
    /// The pair's beak egg (`bsbegghead`).
    pub const EGG_BEAK: PlayerStateId = PlayerStateId(0x09);
    /// The wonderwing's start.
    pub const WONDERWING: PlayerStateId = PlayerStateId(0x1A);
    /// The jump out of the crouch with the wing (A) when Banjo is alone.
    pub const PACK_JUMP: PlayerStateId = PlayerStateId(0x6C);
    /// Banjo alone's C-down move.
    pub const PACK_C_DOWN: PlayerStateId = PlayerStateId(0x16A);
    /// Banjo alone's C-up move.
    pub const PACK_C_UP: PlayerStateId = PlayerStateId(0x163);
    /// Banjo alone's C-right move.
    pub const PACK_C_RIGHT: PlayerStateId = PlayerStateId(0x171);
    /// Banjo alone's C-left move with nobody to pick up.
    pub const PACK_C_LEFT: PlayerStateId = PlayerStateId(0x122);
    /// The pick-up of the passenger the pack found (result 1).
    pub const PICK_UP: PlayerStateId = PlayerStateId(0x129);
    /// The pick-up of the passenger the pack turns towards (result 2).
    pub const PICK_UP_TURNING: PlayerStateId = PlayerStateId(0x128);
    /// Kazooie's crouch (row 0xDD).
    pub const KAZOOIE_CROUCH: PlayerStateId = PlayerStateId(0xDD);
    /// Kazooie's idle.
    pub const KAZOOIE_IDLE: PlayerStateId = PlayerStateId(0xBB);
    /// Kazooie's fall.
    pub const KAZOOIE_FALL: PlayerStateId = PlayerStateId(0xDF);
    /// Kazooie's swimming at the surface.
    pub const KAZOOIE_SWIM: PlayerStateId = PlayerStateId(0x15D);
    /// Kazooie's wing whack out of the crouch.
    pub const KAZOOIE_WING_WHACK: PlayerStateId = PlayerStateId(0xC5);
    /// Kazooie's rear egg.
    pub const KAZOOIE_EGG_REAR: PlayerStateId = PlayerStateId(0x68);
    /// Kazooie's beak egg.
    pub const KAZOOIE_EGG_BEAK: PlayerStateId = PlayerStateId(0x67);
}

/// The state timers the crouch asks (`_batimer_*`).
const SLIDE_TIMER: StepTimerId = StepTimerId(0);
const START_TIMER: StepTimerId = StepTimerId(1);
const IDLE_TIMER: StepTimerId = StepTimerId(2);

/// The ability checks of the move table (`func_800C6E38`).
const ABILITY_C_DOWN: AbilityId = AbilityId(0x21);
const ABILITY_C_UP: AbilityId = AbilityId(0x2A);
const ABILITY_C_RIGHT: AbilityId = AbilityId(0x23);
const ABILITY_C_LEFT: AbilityId = AbilityId(0x27);

/// T1. Who performs a state of the cluster: Banjo with Kazooie on the back, or Kazooie alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rider {
    /// The pair (Banjo with Kazooie on the back).
    Pair,
    /// Kazooie alone.
    Kazooie,
}

/// T4. The phase of the crouch, word 0 of the scratch (the word stays raw, \[O3\]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrouchPhase {
    /// Sliding to a stop.
    Slide = 0,
    /// Standing in the crouch, the fidget timer running.
    Idle = 1,
    /// The fidget animation plays.
    Fidget = 2,
    /// The turn's animation runs to its end.
    TurnEnd = 3,
    /// Turning in place.
    Turning = 4,
}

impl CrouchPhase {
    /// The phase of a scratch word; `None` for any other word (the `switch` has no arm).
    #[must_use]
    pub fn from_word(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Slide),
            1 => Some(Self::Idle),
            2 => Some(Self::Fidget),
            3 => Some(Self::TurnEnd),
            4 => Some(Self::Turning),
            _ => None,
        }
    }

    /// The word of the phase.
    #[must_use]
    pub fn word(self) -> u32 {
        self as u32
    }
}

/// What Kazooie's states do to enter and leave her session (the common enter and exit of her
/// states, `_bskaz_entrypoint_1` and `_2`, the shoes' hooks and the stick's zones): the crouch and
/// the two egg states call them first and last.
pub trait KazooieSessionServices {
    /// `_bskaz_entrypoint_1`. What every state of Kazooie alone does on entry.
    fn enter_kazooie_session(&mut self, player: PlayerSlot);
    /// `_bskaz_entrypoint_2`. What every state of Kazooie alone does on exit.
    fn leave_kazooie_session(&mut self, player: PlayerSlot);
}

/// What the crouch and its move table ask of other owners' code: one method per original callee
/// (the oracle stubs each at its address); beside the services of the Kazooie family and
/// [`KazooieSessionServices`].
pub trait CrouchServices {
    /// `bainput_should_*`. Whether the player's intent asks for a move: the move tables ask for
    /// the six moves of the pair (the wonderwing, the trot, the two eggs, the flap flip, the beak
    /// barge) and Kazooie's two eggs, which the family's `wants` does not carry.
    fn wants_move(&mut self, player: PlayerSlot, intent: Intent) -> bool;
    /// `func_8008E148`. Whether a slip is asked for (the pair).
    fn slip_requested(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009D658`. The slide's loop sound.
    fn play_slide_loop(&mut self, player: PlayerSlot);
    /// `_badust_entrypoint_9`. A puff of dust along the cycle of the feet.
    fn puff_cycle(&mut self, player: PlayerSlot);
    /// `func_8008E23C`. Whether the pair is split up (Banjo alone).
    fn is_split_up(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E0C8`. Whether the backpack is busy.
    fn backpack_busy(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A055C`. The state B asks for when `next` is the state so far.
    fn attack_state(&mut self, player: PlayerSlot, next: PlayerStateId) -> PlayerStateId;
    /// `bs_getTypeOfJump`. The state the jump of the pair begins in.
    fn jump_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_bskaz_entrypoint_3`. The state a jump of Kazooie alone begins in.
    fn kazooie_jump_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_suinv_entrypoint_0`. Spends an item: `state` is set to `success` when the item was
    /// spent and to `failure` when it was not (the original takes the state word by pointer).
    fn spend_item(&mut self, state: &mut i32, failure: i32, success: i32, item: i32, amount: i32);
    /// `_bapackctrl_entrypoint_1` and `func_800CB7C4`. The passenger the backpack picks at a
    /// position: the answer (0 none, 1 and 2 a passenger; 2 turns towards it) and its position.
    fn pick_passenger(&mut self, player: PlayerSlot, position: &Vec3) -> (i32, Vec3);
    /// `func_80094B14`. Whether an egg can be fired (the selected egg is in the supply).
    fn can_fire_egg(&mut self, player: PlayerSlot) -> bool;
}

/// The bound of the module: the family's bound and the crouch's services.
pub trait CrouchBounds: KazooieBounds + CrouchServices + KazooieSessionServices {}

impl<W> CrouchBounds for W where W: KazooieBounds + CrouchServices + KazooieSessionServices {}

// ------------------------------------------------------------------------ the animations (F1 to F5)

/// The animation and the duration of the turn in place, the fidget and the idle's loop.
struct CrouchAnimations {
    turn: i16,
    turn_duration: f32,
    fidget: i16,
    fidget_duration: f32,
    idle: i16,
}

impl Rider {
    fn animations(self) -> CrouchAnimations {
        match self {
            Self::Pair => CrouchAnimations {
                turn: 0x10C,
                turn_duration: 0.5,
                fidget: 0x116,
                fidget_duration: 2.0,
                idle: 0x10C,
            },
            Self::Kazooie => CrouchAnimations {
                turn: 0x28F,
                turn_duration: 0.5,
                fidget: 0x141,
                fidget_duration: 3.5,
                idle: 0x28F,
            },
        }
    }
}

/// Starts the turn in place: the turning animation loops and the phase is "turning".
#[doc(alias = "func_80800000_bscrouch")]
#[doc(alias = "func_80800000_bskazcrouch")]
pub fn start_crouch_turn<W: CrouchBounds>(world: &mut W, player: PlayerSlot, rider: Rider) {
    let animations = rider.animations();
    let settings = KazooieServices::animation_settings(world);
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        i32::from(animations.turn),
        animations.turn_duration,
    );
    set_scratch_word(world, player, 0, CrouchPhase::Turning.word());
}

/// Starts the fidget: its animation plays once and the phase is "fidget".
#[doc(alias = "func_80800034_bscrouch")]
#[doc(alias = "func_80800034_bskazcrouch")]
pub fn start_crouch_fidget<W: CrouchBounds>(world: &mut W, player: PlayerSlot, rider: Rider) {
    let animations = rider.animations();
    let settings = KazooieServices::animation_settings(world);
    world.player_mut(player).animation.play_once_smooth(
        &settings,
        i32::from(animations.fidget),
        animations.fidget_duration,
    );
    set_scratch_word(world, player, 0, CrouchPhase::Fidget.word());
}

/// Goes back to the idle: the loop's animation plays once from its end, the fidget timer runs for
/// two seconds and the phase is "idle".
#[doc(alias = "func_80800068_bscrouch")]
#[doc(alias = "func_80800068_bskazcrouch")]
pub fn resume_crouch_idle<W: CrouchBounds>(world: &mut W, player: PlayerSlot, rider: Rider) {
    let animations = rider.animations();
    let settings = KazooieServices::animation_settings(world);
    let block = world.player_mut(player);
    block.animation.play_once_smooth_from(
        &settings,
        i32::from(animations.idle),
        animations.turn_duration,
        0.9999,
    );
    block.step_timers.set(IDLE_TIMER, 2.0);
    set_scratch_word(world, player, 0, CrouchPhase::Idle.word());
}

/// Sets the turn animation's duration from the turn rate: 0.5 s still, 0.2 s at 180 degrees.
#[doc(alias = "func_808000B4_bscrouch")]
#[doc(alias = "func_808000B4_bskazcrouch")]
pub fn set_turn_animation_speed<W: CrouchBounds>(
    world: &mut W,
    player: PlayerSlot,
    turn_rate: f32,
) {
    let duration = remap_clamped(turn_rate, 0.0, 180.0, 0.5, 0.2);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_duration(duration);
}

/// The two footsteps of the turn in place, at 0.41 and 0.91 of the animation.
#[doc(alias = "func_808000FC_bscrouch")]
#[doc(alias = "func_808000FC_bskazcrouch")]
pub fn crouch_steps<W: CrouchBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::step_at_frame(world, player, 0.41, 4);
    KazooieServices::step_at_frame(world, player, 0.91, 3);
}

// --------------------------------------------------------------------------------- the enter (F6)

/// The state the crouch comes from, as the animation start asks: the pair starts late after the
/// rear egg, the beak egg and the wonderwing, Kazooie after her two egg states.
fn animation_start(rider: Rider, previous: PlayerStateId) -> f32 {
    match rider {
        Rider::Pair => {
            if previous == ids::EGG_BEAK || previous == ids::EGG_REAR || previous == ids::WONDERWING
            {
                0.5357
            } else {
                0.0
            }
        }
        Rider::Kazooie => {
            if previous == ids::KAZOOIE_EGG_BEAK || previous == ids::KAZOOIE_EGG_REAR {
                0.8
            } else {
                0.0
            }
        }
    }
}

/// The enter of both crouches: the animation (late after an egg), the modes, the two timers and
/// the speed at entry, which sets the slide's length (float 0 of the scratch).
pub(crate) fn enter_crouch<W: CrouchBounds>(world: &mut W, player: PlayerSlot, rider: Rider) {
    if rider == Rider::Kazooie {
        world.enter_kazooie_session(player);
    }
    let previous = world.player(player).state.previous();
    let start = animation_start(rider, previous);
    let animation = match rider {
        Rider::Pair => 1,
        Rider::Kazooie => 0xA8,
    };
    let settings = KazooieServices::animation_settings(world);
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(animation);
    controller.set_duration(0.5);
    controller.set_playback_type(PlaybackType::Once);
    controller.set_start(start);
    controller.start();
    let block = world.player_mut(player);
    block.animation.set_update_mode(PlayerAnimUpdateMode(1));
    block.yaw.set_update_mode(YawUpdateMode(3));
    block.yaw.set_bounded_speed(350.0, 14.0);
    block.turn_control.set_mode(TurnMode(7));
    block.turn_control.set_threshold(8.0);
    set_physics_mode(world, player, PlayerPhysicsMode(3));
    let block = world.player_mut(player);
    block.step_timers.set(SLIDE_TIMER, 0.7);
    block.step_timers.set(START_TIMER, 0.2);
    let velocity = block.physics.velocity();
    let speed = (velocity.x * velocity.x + velocity.z * velocity.z).sqrt();
    block.scratch.floats[0] = speed;
    if speed > 140.0 {
        world.play_slide_loop(player);
    }
    if let Some(yaw) = yaw_of_xz_vector(&velocity) {
        world.player_mut(player).physics.set_target_yaw(yaw);
    }
    set_scratch_word(world, player, 0, 0);
}

/// `bscrouch_entrypoint_0`. The pair's crouch's enter hook.
#[doc(alias = "bscrouch_entrypoint_0")]
#[doc(alias = "_bscrouch_entrypoint_0")]
pub fn crouch_enter<W: CrouchBounds>(world: &mut W, player: PlayerSlot) {
    enter_crouch(world, player, Rider::Pair);
}

// -------------------------------------------------------------------------------- the update (F7)

/// A frame of both crouches: the two timers count down, the slide's speed follows the first, the
/// phase's work, then the decision tail ([`crouch_decision_tail`]).
pub(crate) fn update_crouch<W: CrouchBounds>(world: &mut W, player: PlayerSlot, rider: Rider) {
    let delta = KazooieServices::frame_delta(world);
    let block = world.player_mut(player);
    block.step_timers.count_down(SLIDE_TIMER, delta);
    block.step_timers.count_down(START_TIMER, delta);
    let entry_speed = block.scratch.floats[0];
    let target_speed = remap_clamped(
        block.step_timers.get(SLIDE_TIMER),
        0.0,
        0.3,
        0.0,
        entry_speed,
    );
    block.physics.set_target_speed(target_speed);
    if 220.0 < target_speed {
        world.puff_cycle(player);
    }
    if 160.0 < target_speed {
        world.play_slide_loop(player);
    }
    let block = world.player_mut(player);
    if block.stick.distance() == 0.0 {
        let yaw = block.yaw.get();
        block.yaw.set_ideal(yaw);
    }
    let turn_rate = abs_f32(signed_angle_difference(block.yaw.ideal(), block.yaw.get()));
    crouch_phase_step(world, player, rider, target_speed, turn_rate);
    crouch_decision_tail(world, player, rider);
}

/// The phase's work of a frame of the crouch (the original's `switch`).
fn crouch_phase_step<W: CrouchBounds>(
    world: &mut W,
    player: PlayerSlot,
    rider: Rider,
    target_speed: f32,
    turn_rate: f32,
) {
    match CrouchPhase::from_word(scratch_word(world, player, 0)) {
        Some(CrouchPhase::Slide) => {
            if target_speed == 0.0 {
                world.player_mut(player).step_timers.set(IDLE_TIMER, 2.0);
                set_scratch_word(world, player, 0, CrouchPhase::Idle.word());
            }
        }
        Some(CrouchPhase::Idle) => {
            if turn_rate != 0.0 {
                start_crouch_turn(world, player, rider);
            } else {
                let delta = KazooieServices::frame_delta(world);
                let timers = &mut world.player_mut(player).step_timers;
                timers.count_down(IDLE_TIMER, delta);
                if timers.is_zero(IDLE_TIMER) {
                    start_crouch_fidget(world, player, rider);
                }
            }
        }
        Some(CrouchPhase::Fidget) => {
            if turn_rate != 0.0 {
                start_crouch_turn(world, player, rider);
            } else if world.player(player).animation.controller().is_stopped() {
                resume_crouch_idle(world, player, rider);
            }
        }
        Some(CrouchPhase::Turning) => {
            set_turn_animation_speed(world, player, turn_rate);
            crouch_steps(world, player);
            if turn_rate == 0.0 {
                let controller = world.player_mut(player).animation.controller_mut();
                if controller.animation_timer() <= 0.5 {
                    controller.set_subrange(0.0, 0.5);
                } else {
                    controller.set_subrange(0.0, 1.0);
                }
                controller.set_playback_type(PlaybackType::Once);
                set_scratch_word(world, player, 0, CrouchPhase::TurnEnd.word());
            }
        }
        Some(CrouchPhase::TurnEnd) => {
            set_turn_animation_speed(world, player, turn_rate);
            crouch_steps(world, player);
            if turn_rate != 0.0 {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_playback_type(PlaybackType::Loop);
                set_scratch_word(world, player, 0, CrouchPhase::Turning.word());
            } else if world.player(player).animation.controller().is_stopped() {
                let block = world.player_mut(player);
                let yaw = block.yaw.get();
                block.yaw.set_ideal(yaw);
                resume_crouch_idle(world, player, rider);
            }
        }
        None => {}
    }
}

/// The decision of a frame of the crouch: a slip is the drone's slide, the pair also falls far,
/// the move table (the idle goes on only when the start timer has run out), the water, then the
/// state change.
fn crouch_decision_tail<W: CrouchBounds>(world: &mut W, player: PlayerSlot, rider: Rider) {
    let mut next = PlayerStateId::NONE;
    match rider {
        Rider::Pair => {
            if world.slip_requested(player) {
                next = StateAnswers::drone_state(world, player, DroneRequest::Slide);
            }
            if KazooieServices::is_falling_far(world, player) {
                next = ids::FALL;
            }
            next = crouch_next_state(world, player, next);
            if next == ids::IDLE && !world.player(player).step_timers.is_zero(START_TIMER) {
                next = PlayerStateId::NONE;
            }
            if KazooieServices::in_water(world, player) {
                next = PlayerStateId::SWIM;
            }
        }
        Rider::Kazooie => {
            if KazooieServices::sliding_on_steep(world, player) {
                next = StateAnswers::drone_state(world, player, DroneRequest::Slide);
            }
            next = super::kazooie::crouch::kazooie_crouch_next_state(world, player, next);
            if next == ids::KAZOOIE_IDLE && !world.player(player).step_timers.is_zero(START_TIMER) {
                next = PlayerStateId::NONE;
            }
            if KazooieServices::in_water(world, player) {
                next = ids::KAZOOIE_SWIM;
            }
        }
    }
    KazooieServices::set_state(world, player, next);
}

/// `bscrouch_entrypoint_1`. The pair's crouch's update hook.
#[doc(alias = "bscrouch_entrypoint_1")]
#[doc(alias = "_bscrouch_entrypoint_1")]
pub fn crouch_update<W: CrouchBounds>(world: &mut W, player: PlayerSlot) {
    update_crouch(world, player, Rider::Pair);
}

/// `bscrouch_entrypoint_2`. The pair's crouch's exit hook: nothing (the table names it).
#[doc(alias = "bscrouch_entrypoint_2")]
#[doc(alias = "_bscrouch_entrypoint_2")]
pub fn crouch_exit<W: CrouchBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The interrupt entry of the pair's crouch row (`func_8009AB78`, 4c's).
pub fn crouch_interrupt<W: CrouchBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt_carrying(world, player);
}

/// The crouch's row of the state table (`D_80800990_bscrouch`): the exit, the enter, the update
/// and the interrupt hook of a script.
#[doc(alias = "bscrouch_entrypoint_3")]
#[doc(alias = "_bscrouch_entrypoint_3")]
#[must_use]
pub fn crouch_hook<W: CrouchBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        crouch_exit::<W>,
        crouch_enter::<W>,
        crouch_update::<W>,
        crouch_interrupt::<W>,
    )
}

// ------------------------------------------------------------------------- the move table (F11, F12)

/// The passenger the pack found, for the C-left move (`func_808006A4_bscrouch`): the answer of
/// the pack's choice (0 none, 1 and 2 a passenger); with answer 2 the player turns towards it.
#[doc(alias = "func_808006A4_bscrouch")]
pub fn pick_pack_passenger<W: CrouchBounds>(world: &mut W, player: PlayerSlot) -> i32 {
    let position = world.player(player).position.get();
    let (answer, target) = world.pick_passenger(player, &position);
    if answer == 2 {
        let yaw = yaw_between_points(&position, &target);
        world.player_mut(player).yaw.set_ideal(yaw);
    }
    answer
}

/// The state a crouch goes on to (`bscrouch_entrypoint_4`): Z released goes to the idle (B and A
/// may ask another); Banjo alone has his C moves; the pair together has the wonderwing, the trot,
/// the eggs, the flap flip and the beak barge, the last that applies winning. `next` is the state
/// so far.
#[doc(alias = "bscrouch_entrypoint_4")]
#[doc(alias = "_bscrouch_entrypoint_4")]
pub fn crouch_next_state<W: CrouchBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    if released(world, player, ControllerButton::Z) {
        let mut next = ids::IDLE;
        if pressed(world, player, ControllerButton::B) {
            next = CrouchServices::attack_state(world, player, next);
        }
        if pressed(world, player, ControllerButton::A) {
            next = world.jump_state(player);
        }
        return next;
    }
    if world.is_split_up(player) {
        crouch_move_alone(world, player, next)
    } else {
        crouch_move_together(world, player, next)
    }
}

/// Banjo alone: the pack's moves on the C buttons (the first that applies wins), then A.
fn crouch_move_alone<W: CrouchBounds>(
    world: &mut W,
    player: PlayerSlot,
    mut next: PlayerStateId,
) -> PlayerStateId {
    if pressed(world, player, ControllerButton::CDown)
        && KazooieServices::ability_learned(world, ABILITY_C_DOWN)
    {
        next = ids::PACK_C_DOWN;
    } else if pressed(world, player, ControllerButton::CUp)
        && KazooieServices::ability_learned(world, ABILITY_C_UP)
    {
        next = ids::PACK_C_UP;
    } else if pressed(world, player, ControllerButton::CRight)
        && KazooieServices::ability_learned(world, ABILITY_C_RIGHT)
    {
        next = ids::PACK_C_RIGHT;
    } else if pressed(world, player, ControllerButton::CLeft)
        && KazooieServices::ability_learned(world, ABILITY_C_LEFT)
    {
        if world.backpack_busy(player) {
            match pick_pack_passenger(world, player) {
                1 => next = ids::PICK_UP,
                2 => next = ids::PICK_UP_TURNING,
                _ => {}
            }
        } else {
            next = ids::PACK_C_LEFT;
        }
    }
    if pressed(world, player, ControllerButton::A) {
        next = ids::PACK_JUMP;
    }
    next
}

/// The pair together: the last move that applies wins.
fn crouch_move_together<W: CrouchBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut state = next.0;
    if world.wants_move(player, Intent::Wonderwing) {
        world.spend_item(&mut state, -1, ids::WONDERWING.0, 0x47, 1);
    }
    if world.wants_move(player, Intent::TalonTrot) {
        state = PlayerStateId::TALON_TROT.0;
    }
    if world.wants_move(player, Intent::PoopEgg) && world.can_fire_egg(player) {
        state = ids::EGG_REAR.0;
    }
    if world.wants_move(player, Intent::ShootEgg) && world.can_fire_egg(player) {
        state = ids::EGG_BEAK.0;
    }
    if world.wants_move(player, Intent::FlapFlip) {
        state = PlayerStateId::FLAP_FLIP.0;
    }
    if world.wants_move(player, Intent::BeakBarge) {
        state = PlayerStateId::BEAK_BARGE.0;
    }
    PlayerStateId(state)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) mod world;
