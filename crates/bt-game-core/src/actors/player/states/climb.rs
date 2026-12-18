//! `actors::player::states::climb` (TU `bs/climb.c`, overlay `bsclimb`): the pair (and Banjo alone)
//! climbing a pole, a vine or a ladder. Three states of one session (the state class
//! [`StateClass::CLIMB`]): the idle (0x4F), which holds on and now and then looks around, the move
//! (0x50), which goes up or down by the stick with a step sound per climb surface, and the locked
//! hold (0x9E) while a control lock is in force. The climbable keeps the session alive by sending the
//! interrupt [`InterruptId::CLIMB`] every frame; a frame without it lets go (the state stand). At the
//! top the player jumps off, or the drone's jump takes it to the climbable's exit point.
//!
//! Equivalence decisions:
//! - The scratch words are views: word 0 is the idle's phase ([`ClimbIdlePhase`]), word 1 the flag
//!   that the climbable sent its interrupt in this frame (`climbable held`, 0 or 1), the first scratch
//!   float is the idle's countdown to the next look around.
//! - The step sounds are ROM content ([`ClimbSounds`], `D_808008C0_bsclimb`, three rows of 20
//!   bytes, read through [`ClimbTablesWorld`]; no value is written here). The row of a surface is
//!   `surface - 1`; a surface outside 1 to 3 reads beside the table in the original and panics here
//!   ("climb: no step sound for surface N"; the placed climbables offer 1 to 3 only, plan Q-4dS1-12).
//! - The three exits (`bsclimb_entrypoint_2`, `_6`, `_10`) and `func_808001D0_bsclimb` are the one
//!   [`climb_exit`]; `func_808000E8_bsclimb` is [`set_up_climb`], the start every state of the session
//!   shares. The idle's and the move's updates end in the same tests (`climb_tail`).
//! - The state tables (`D_808008FC_bsclimb`, `D_8080090C_bsclimb`, `D_8080091C_bsclimb`) are the
//!   getters [`climb_idle_hook`], [`climb_move_hook`] and [`climb_locked_hook`]; the interrupt entry
//!   of every table is [`climb_interrupt`]. The last table's fifth entry is NULL and no script.
//! - The climb target's queries (`func_80098634`, `func_8009861C`, `func_80098590`, `func_800985B8`,
//!   `func_8009864C`, `func_80098640`, `func_800985C4`), the collision, the forced camera, the class
//!   tests, the interrupt block, the random number, the time step, the fall height and the effect
//!   source are services, one method per original callee ([`ClimbServices`]); the yaw, turn,
//!   stick, physics and animation blocks of the player are data and run in the port.
//! - The pitches of the step sounds and the floats `func_808000E8_bsclimb` hands the yaw, stick,
//!   physics and collision callees travel as integer bits in the original (the callees are declared
//!   without a prototype); the port passes the floats, which carry the same bits.
//!
//! # Panics
//!
//! [`play_climb_step`] panics for a surface outside 1 to 3 and a state beyond the state table
//! panics through the table's own index.

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use super::walk::WalkServices;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::movement::climb_target::ClimbKind;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    AbilityId, ControlLock, InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, PlayersState, StateClass, StateHook, StateScript, TurnMode,
    YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::scalar::{abs_f32, remap_clamped_mirrored};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;

/// A row of the climb sounds (T1): the sound of a climb surface and the pitch and volume of its two
/// steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClimbSoundRow {
    /// The sound (the row's second halfword; the first is not read).
    pub sound: i16,
    /// The pitch and the volume of step 0 and step 1.
    pub steps: [(f32, i32); 2],
}

/// The overlay's step sounds (T1), read from the ROM: `D_808008C0_bsclimb`, three rows of 20 bytes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClimbSounds {
    /// The rows, by climb surface minus one.
    pub rows: Vec<ClimbSoundRow>,
}

/// Where the climb states read their tables.
pub trait ClimbTablesWorld {
    /// The overlay's step sounds.
    fn climb_sounds(&self) -> &ClimbSounds;
}

/// The idle's phase (T2; scratch word 0): holding on, or looking around until the animation ends.
/// Other values do nothing in the original's `switch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ClimbIdlePhase {
    /// Holding on; the countdown runs.
    Holding = 0,
    /// The look-around animation plays.
    LookingAround = 1,
}

impl ClimbIdlePhase {
    /// The phase of a scratch word; `None` for a value the original's `switch` ignores.
    #[must_use]
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Holding),
            1 => Some(Self::LookingAround),
            _ => None,
        }
    }
}

/// What the climb states ask of other owners' code beside [`AttackServices`] and [`WalkServices`]
/// (one method per original callee; the verification adapter answers each by a stub at the callee's
/// address).
pub trait ClimbServices {
    /// `func_8009E77C`. Whether the state before the current one is of a class.
    fn previous_is(&mut self, player: PlayerSlot, class: StateClass) -> bool;
    /// `func_8009E74C`. Whether the state the player changes to is of a class.
    fn next_is(&mut self, player: PlayerSlot, class: StateClass) -> bool;
    /// `func_80098634`, called without arguments. The climb surface the climbable offers (the
    /// offer's low byte).
    fn climb_surface(&mut self) -> u8;
    /// `func_8009861C`, called without arguments. The kind of the climbable.
    fn climb_kind(&mut self) -> ClimbKind;
    /// `func_80098590`. The bottom of the climbable.
    fn climb_bottom(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800985B8`. The height of the bottom.
    fn climb_bottom_y(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009864C`. The height of the top.
    fn climb_top_y(&mut self, player: PlayerSlot) -> f32;
    /// `func_80098640`. How the climbable's top is left (2: the player jumps off at the top).
    fn climb_top_exit(&mut self, player: PlayerSlot) -> u8;
    /// `func_800985C4`. The point the drone's jump takes the player to from the top, if the
    /// climbable has one.
    fn climb_exit_point(&mut self, player: PlayerSlot) -> Option<Vec3>;
    /// `func_8008FE68`. The position of the main player.
    fn main_player_position(&mut self) -> Vec3;
    /// `func_800961AC`. Sets the collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `func_800959C8`. Sets the collision's lift and radius.
    fn set_collision_size(&mut self, player: PlayerSlot, lift: f32, radius: f32);
    /// `func_80095A40`. Puts the collision's lift and radius back.
    fn reset_collision_size(&mut self, player: PlayerSlot);
    /// `func_800A4DA4`. Forces a camera type.
    fn force_camera(&mut self, player: PlayerSlot, camera: i32);
    /// `func_800A4E30`. Clears the forced camera type.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `func_800DC0C0`. A random float in `[0, 1)`.
    fn next_unit(&mut self) -> f32;
    /// `func_800D8FF8`. The frame's time step in seconds.
    fn time_step(&mut self) -> f32;
    /// `func_800956B8`. Starts the fall height over.
    fn reset_fall_height(&mut self, player: PlayerSlot);
    /// `func_8009CC68`, called without arguments. The kind of the top control lock.
    fn control_lock_top(&mut self) -> ControlLock;
    /// `func_8009E6EC`. The code of the interrupt being delivered.
    fn interrupt_id(&mut self, player: PlayerSlot) -> InterruptId;
    /// `func_8009E830`. Stores what the state answered to the interrupt.
    fn set_reply(&mut self, player: PlayerSlot, reply: InterruptReply);
    /// `func_8009DF94`, declared with four `s32` arguments: a sound on the effect source at a
    /// pitch and a volume (the pitch travels as the bits of its float).
    fn play_step_effect(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
}

/// The bound of the climb states' functions.
pub trait ClimbBounds:
    PlayersState + AttackServices + WalkServices + ClimbServices + ClimbTablesWorld
{
}

impl<W> ClimbBounds for W where
    W: PlayersState + AttackServices + WalkServices + ClimbServices + ClimbTablesWorld
{
}

/// The states the session leads to.
const STAND_STATE: PlayerStateId = PlayerStateId(0x01);
const JUMP_STATE: PlayerStateId = PlayerStateId(0x05);
const IDLE_STATE: PlayerStateId = PlayerStateId(0x4F);
pub const MOVE_STATE: PlayerStateId = PlayerStateId(0x50);
pub const FORCED_JUMP_STATE: PlayerStateId = PlayerStateId(0x51);

/// The scratch words and floats.
const PHASE_WORD: usize = 0;
const HELD_WORD: usize = 1;
const COUNTDOWN_FLOAT: usize = 0;

/// The animations of the states and their durations.
const IDLE_ANIMATION: i32 = 0xB2;
const IDLE_DURATION: f32 = 2.64;
const LOOK_ANIMATION: i32 = 0xB1;
const LOOK_DURATION: f32 = 2.96;
const MOVE_ANIMATION: i32 = 10;
const MOVE_DURATION: f32 = 0.9;

/// The ability the idle's start uses.
const CLIMB_ABILITY: AbilityId = AbilityId(0x40);

/// The top exit that jumps off.
const JUMP_OFF_EXIT: u8 = 2;
/// The kind of climbable (a wall) that sets the turn's mode 3; every other sets 6.
const WALL_TURN: TurnMode = TurnMode(3);
const POLE_TURN: TurnMode = TurnMode(6);

/// The stick's dead zone and the climb speeds it maps to.
const STICK_DEAD_ZONE: f32 = 0.03;
const SLOWEST_CLIMB: f32 = 100.0;
const FASTEST_CLIMB: f32 = 300.0;
/// The vertical velocity below which a player that does not move goes back to the idle.
const IDLE_VELOCITY: f32 = 30.0;

/// The marks of the move's animation where a step sounds.
const FIRST_STEP_MARK: f32 = 0.25;
const SECOND_STEP_MARK: f32 = 0.75;

/// Plays the step sound of the climb surface (`func_80800000_bsclimb`): the row `surface - 1` of the
/// sounds, its step `step` (0 or 1).
///
/// # Panics
///
/// "climb: no step sound for surface N" for a surface outside 1 to 3, where the original reads
/// beside the table.
#[doc(alias = "func_80800000_bsclimb")]
pub fn play_climb_step<W: ClimbBounds>(world: &mut W, player: PlayerSlot, step: usize) {
    let surface = world.climb_surface();
    let row = *world
        .climb_sounds()
        .rows
        .get(usize::from(surface).wrapping_sub(1))
        .unwrap_or_else(|| panic!("climb: no step sound for surface {surface}"));
    let (pitch, volume) = row.steps[step];
    world.play_step_effect(player, i32::from(row.sound), pitch, volume);
}

/// Sets the target velocity from the stick (`func_8080005C_bsclimb`): straight up or down, 0 inside
/// the stick's dead zone, else 100 to 300 by how far the stick is pushed, mirrored below 0.
#[doc(alias = "func_8080005C_bsclimb")]
pub fn climb_by_stick<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    let stick_y = this.stick.y();
    let speed = if abs_f32(stick_y) < STICK_DEAD_ZONE {
        0.0
    } else {
        remap_clamped_mirrored(stick_y, STICK_DEAD_ZONE, 1.0, SLOWEST_CLIMB, FASTEST_CLIMB)
    };
    this.physics
        .set_target_velocity(Some(&Vec3::new(0.0, speed, 0.0)));
}

/// The start every state of the session shares (`func_808000E8_bsclimb`): the turn follows the
/// kind of the climbable, the yaw and the stick are set for climbing, the physics and the collision
/// are the climb's, the camera is forced and the backpack hangs in pose 4 (when the pair is split
/// and nothing rides in it).
#[doc(alias = "func_808000E8_bsclimb")]
pub fn set_up_climb<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    let turn = if world.climb_kind() == ClimbKind::WALL {
        WALL_TURN
    } else {
        POLE_TURN
    };
    let this = world.player_mut(player);
    this.turn_control.set_mode(turn);
    this.yaw.set_update_mode(YawUpdateMode(3));
    this.yaw.set_bounded_speed(500.0, 15.0);
    this.stick.set_zone_max(0, STICK_DEAD_ZONE);
    this.stick.set_zone_max(1, 1.0);
    set_physics_mode(world, player, PlayerPhysicsMode(0xA));
    world.player_mut(player).physics.set_approach_rate(10.0);
    world.set_collision_mode(player, CollisionMode::CLIMB);
    world.set_collision_size(player, 80.0, 10.0);
    world.force_camera(player, 0xC);
    if world.apart_and_backpack_free(player) {
        world.set_backpack_pose(player, 4);
    }
}

/// The end of a state of the session (`func_808001D0_bsclimb`, and `bsclimb_entrypoint_2`, `_6` and
/// `_10`, the three exits), unless the state after is one of it: the forced camera is cleared, the
/// stick's zones, the animation's mode, the physics and the collision go back to their usual and the
/// backpack hangs in pose 3 (as at the start).
#[doc(alias = "func_808001D0_bsclimb")]
#[doc(alias = "bsclimb_entrypoint_2")]
#[doc(alias = "bsclimb_entrypoint_6")]
#[doc(alias = "bsclimb_entrypoint_10")]
pub fn climb_exit<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    if world.next_is(player, StateClass::CLIMB) {
        return;
    }
    world.clear_forced_camera(player);
    let this = world.player_mut(player);
    this.stick.reset_zones();
    this.animation.set_update_mode(PlayerAnimUpdateMode(1));
    set_physics_mode(world, player, PlayerPhysicsMode(2));
    world.set_collision_mode(player, CollisionMode::SWEEP);
    world.reset_collision_size(player);
    if world.apart_and_backpack_free(player) {
        world.set_backpack_pose(player, 3);
    }
}

/// Starts the idle's countdown to the next look around (`func_80800258_bsclimb`): a random part of
/// `range` above `base` seconds.
#[doc(alias = "func_80800258_bsclimb")]
pub fn start_idle_countdown<W: ClimbBounds>(
    world: &mut W,
    player: PlayerSlot,
    base: f32,
    range: f32,
) {
    let draw = world.next_unit();
    world.player_mut(player).scratch.floats[COUNTDOWN_FLOAT] = draw * range + base;
}

/// Whether the player climbs (`func_80800298_bsclimb`): the target velocity is not 0 or the yaw is
/// not the ideal one.
#[doc(alias = "func_80800298_bsclimb")]
#[must_use]
pub fn climbing_moves<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let this = world.player(player);
    abs_f32(this.physics.target_velocity_y()) > 0.0 || this.yaw.get() != this.yaw.ideal()
}

/// The tail of the idle's and the move's updates (the end of both in the original): A jumps off, a
/// frame without the climbable's interrupt lets go, and the flag is cleared; then the state is asked
/// for.
#[must_use]
fn climb_tail<W: ClimbBounds>(
    world: &mut W,
    player: PlayerSlot,
    mut next: PlayerStateId,
) -> PlayerStateId {
    if world.button_pressed(player, ControllerButton::A) {
        next = JUMP_STATE;
    }
    if world.player(player).scratch.words[HELD_WORD] == 0 {
        next = STAND_STATE;
    }
    world.player_mut(player).scratch.words[HELD_WORD] = 0;
    next
}

/// The idle's start (`bsclimb_entrypoint_0`): unless the state before was of the session, the player
/// turns to face the bottom of the climbable; the animation, the session's start and the countdown
/// follow.
#[doc(alias = "bsclimb_entrypoint_0")]
pub fn climb_idle_enter<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    let main = world.main_player_position();
    let bottom = world.climb_bottom(player);
    if !world.previous_is(player, StateClass::CLIMB) {
        // The callee stores 0.0 for two equal points.
        let yaw = yaw_towards_point(&main, &bottom).unwrap_or(0.0);
        let this = world.player_mut(player);
        this.yaw.set_ideal(yaw);
        this.yaw.apply_ideal();
    }
    world.use_ability(CLIMB_ABILITY);
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    this.animation
        .play_loop_smooth(&settings, IDLE_ANIMATION, IDLE_DURATION);
    this.animation.set_update_mode(PlayerAnimUpdateMode(1));
    set_up_climb(world, player);
    world.player_mut(player).scratch.words[HELD_WORD] = 1;
    start_idle_countdown(world, player, 1.0, 0.5);
    world.player_mut(player).scratch.words[PHASE_WORD] = ClimbIdlePhase::Holding as u32;
}

/// A frame of the idle (`bsclimb_entrypoint_1`): the countdown runs and a look around plays when it
/// ends, then the next countdown starts; the stick sets the velocity, and a player that moves climbs.
#[doc(alias = "bsclimb_entrypoint_1")]
pub fn climb_idle_update<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.reset_fall_height(player);
    match ClimbIdlePhase::of(world.player(player).scratch.words[PHASE_WORD]) {
        Some(ClimbIdlePhase::Holding) => {
            let step = world.time_step();
            let this = world.player_mut(player);
            this.scratch.floats[COUNTDOWN_FLOAT] -= step;
            if this.scratch.floats[COUNTDOWN_FLOAT] <= 0.0 {
                let settings = world.animation_settings();
                let this = world.player_mut(player);
                this.animation
                    .play_once_smooth(&settings, LOOK_ANIMATION, LOOK_DURATION);
                this.scratch.words[PHASE_WORD] = ClimbIdlePhase::LookingAround as u32;
            }
        }
        Some(ClimbIdlePhase::LookingAround) if world.player(player).animation.is_stopped() => {
            let settings = world.animation_settings();
            world.player_mut(player).animation.play_loop_smooth(
                &settings,
                IDLE_ANIMATION,
                IDLE_DURATION,
            );
            start_idle_countdown(world, player, 3.0, 4.0);
            world.player_mut(player).scratch.words[PHASE_WORD] = ClimbIdlePhase::Holding as u32;
        }
        Some(ClimbIdlePhase::LookingAround) | None => {}
    }
    climb_by_stick(world, player);
    if climbing_moves(world, player) {
        next = MOVE_STATE;
    }
    let next = climb_tail(world, player, next);
    world.set_state(player, next);
}

/// The idle's state table (`D_808008FC_bsclimb`, `bsclimb_entrypoint_3`): the hook of a script.
#[doc(alias = "bsclimb_entrypoint_3")]
#[must_use]
pub fn climb_idle_hook<W: ClimbBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        climb_exit::<W>,
        climb_idle_enter::<W>,
        climb_idle_update::<W>,
        climb_interrupt::<W>,
    )
}

/// The move's start (`bsclimb_entrypoint_4`): the climbing animation with the durations the speed
/// scales it between, and the session's start.
#[doc(alias = "bsclimb_entrypoint_4")]
pub fn climb_move_enter<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    this.animation
        .play_loop_smooth(&settings, MOVE_ANIMATION, MOVE_DURATION);
    this.animation.set_update_mode(PlayerAnimUpdateMode(3));
    this.animation.set_duration_range(0.3, 1.5);
    this.animation.set_speed_range(100.0, 300.0, 0.6, 0.4);
    set_up_climb(world, player);
}

/// A frame of the move (`bsclimb_entrypoint_5`): the stick sets the velocity, the steps sound at
/// their marks; a player that stopped goes back to the idle, one that reached the bottom stands, one
/// that reached a top with the jump-off exit jumps to the climbable's exit point (or off).
#[doc(alias = "bsclimb_entrypoint_5")]
pub fn climb_move_update<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.reset_fall_height(player);
    climb_by_stick(world, player);
    if world.player(player).animation.is_at(FIRST_STEP_MARK) {
        play_climb_step(world, player, 0);
    }
    if world.player(player).animation.is_at(SECOND_STEP_MARK) {
        play_climb_step(world, player, 1);
    }
    if !climbing_moves(world, player)
        && world.player(player).physics.vertical_velocity() < IDLE_VELOCITY
    {
        next = IDLE_STATE;
    }
    let height = world.position(player).y;
    // The collision holds the player on the bottom and the top, so the heights compare exactly.
    if world.player(player).physics.target_velocity_y() < 0.0
        && world.climb_bottom_y(player) == height
    {
        next = STAND_STATE;
    }
    if world.climb_top_exit(player) == JUMP_OFF_EXIT
        && world.player(player).physics.target_velocity_y() > 0.0
        && world.climb_top_y(player) == height
    {
        next = match world.climb_exit_point(player) {
            Some(point) => world.drone_state(player, DroneRequest::JumpTo(&point)),
            None => FORCED_JUMP_STATE,
        };
    }
    let next = climb_tail(world, player, next);
    world.set_state(player, next);
}

/// The move's state table (`D_8080090C_bsclimb`, `bsclimb_entrypoint_7`): the hook of a script.
#[doc(alias = "bsclimb_entrypoint_7")]
#[must_use]
pub fn climb_move_hook<W: ClimbBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        climb_exit::<W>,
        climb_move_enter::<W>,
        climb_move_update::<W>,
        climb_interrupt::<W>,
    )
}

/// The locked hold's start (`bsclimb_entrypoint_8`): the idle animation, the session's start and the
/// physics standing still.
#[doc(alias = "bsclimb_entrypoint_8")]
pub fn climb_locked_enter<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    this.animation
        .play_loop_smooth(&settings, IDLE_ANIMATION, IDLE_DURATION);
    this.animation.set_update_mode(PlayerAnimUpdateMode(1));
    set_up_climb(world, player);
    set_physics_mode(world, player, PlayerPhysicsMode(7));
}

/// A frame of the locked hold (`bsclimb_entrypoint_9`): the idle once no control lock is in force.
#[doc(alias = "bsclimb_entrypoint_9")]
pub fn climb_locked_update<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    let next = if world.control_lock_top() == ControlLock::NONE {
        IDLE_STATE
    } else {
        PlayerStateId::NONE
    };
    world.set_state(player, next);
}

/// The locked hold's state table (`D_8080091C_bsclimb`, `bsclimb_entrypoint_11`): the hook of a
/// script.
#[doc(alias = "bsclimb_entrypoint_11")]
#[must_use]
pub fn climb_locked_hook<W: ClimbBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        climb_exit::<W>,
        climb_locked_enter::<W>,
        climb_locked_update::<W>,
        climb_interrupt::<W>,
    )
}

/// The interrupt of the three states (`bsclimb_entrypoint_12`): the climbable's interrupt marks it
/// as holding on and is answered with 1 (and no state change); every other is answered by default.
#[doc(alias = "bsclimb_entrypoint_12")]
pub fn climb_interrupt<W: ClimbBounds>(world: &mut W, player: PlayerSlot) {
    if world.interrupt_id(player) == InterruptId::CLIMB {
        world.player_mut(player).scratch.words[HELD_WORD] = 1;
    } else {
        <W as StateAnswers>::answer_interrupt(world, player);
        return;
    }
    world.set_reply(player, InterruptReply(1));
    world.set_state(player, PlayerStateId::NONE);
}

#[cfg(test)]
mod tests;
