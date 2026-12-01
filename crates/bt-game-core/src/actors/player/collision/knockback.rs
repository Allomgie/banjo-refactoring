//! The knockback block (`Knockback`) and its functions (`overlays/ba/bounce.c`).
//!
//! The hurt states of wave 4d use it when the player is hit: it saves gravity and terminal speed, then
//! either throws the player on an arc to the attacker's point (reaction kinds 0xE and 0x10) or pushes
//! it away from the attacker; a phase tells the states when the flight is over; leaving restores the
//! physics and tells the attacker.
//!
//! Step K0-b (core, level 0) ported the setter of the attacker (`babounce_entrypoint_7`); the rest
//! is wave 4c's rest of `g4/collision_knockback`. `babounce_entrypoint_0` (the size) is dropped
//! (D-20).
//!
//! **The world.** [`KnockbackWorld`] is the narrow trait of what the functions ask of the rest of
//! the game: the interrupt's words, the hit's kind and origin, the position, the sounds, the face,
//! the invulnerability, the marker, the model's facing, the state machine's mode setter, the
//! animation and the first-person camera. The physics, the yaw, the roll, the pitch, the step
//! timers, the reaction table and the three blocks of this module are the world's state.
//!
//! **Stop points.** The arc divides by the flight time: a flight time of 0 gives an infinity or, with
//! the point straight above or below, 0/0 (the console stops; the port yields NaN: category A, the
//! specification keeps the flight time above 0).

pub mod reaction;
pub mod spin_out;

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::movement::physics::reset_terminal_velocity;
use crate::actors::player::state_machine::helpers::fall_time;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayersState, StepTimerId, TurnMode,
    YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

/// The step timer the arc counts its flight down on.
const FLIGHT_TIMER: StepTimerId = StepTimerId(6);
/// The message the attacker is told when the knockback ends (`func_8010114C(attacker, 0xA1, 0)`).
const ATTACKER_RELEASED: Message = Message(0xA1);

/// T2. +0x28.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Knockback {
    pub duration: f32,
    pub landing_duration: f32,
    pub flight_time: f32,
    pub phase: KnockbackPhase,
    pub mode: u8,
    pub attacker: Option<MarkerId>,
    pub saved_gravity: f32,
    pub saved_terminal: f32,
    pub gravity: f32,
}

/// The phase of the knockback \[O2\]: 0 before it starts, then 1 done, 2 pushed, 3 thrown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KnockbackPhase(pub u8);

impl KnockbackPhase {
    /// The knockback is over.
    pub const DONE: Self = Self(1);
    /// The player is pushed away along the ground.
    pub const PUSHED: Self = Self(2);
    /// The player is thrown on an arc.
    pub const THROWN: Self = Self(3);
}

impl Knockback {
    /// Stores the marker that hit the player (`babounce_entrypoint_7`).
    #[doc(alias = "babounce_entrypoint_7")]
    #[doc(alias = "_babounce_entrypoint_7")]
    pub fn set_attacker(&mut self, attacker: Option<MarkerId>) {
        self.attacker = attacker;
    }

    /// The phase (`babounce_entrypoint_1`).
    #[doc(alias = "babounce_entrypoint_1")]
    #[doc(alias = "_babounce_entrypoint_1")]
    pub fn phase(&self) -> KnockbackPhase {
        self.phase
    }
}

/// What the knockback's functions ask of the rest of the game. One method for each original function
/// called, so that the oracle can stub each at its address (INTERFACE §5.1). The concrete `World`
/// implements it by forwarding.
pub trait KnockbackWorld: PlayersState + MovementDataAccess {
    /// The frame's time step (the step timers' decrement reads it).
    fn frame_delta(&mut self) -> f32;
    /// `func_80099A58`. A word of the player's interrupt block.
    fn interrupt_word(&mut self, player: PlayerSlot, index: usize) -> i32;
    /// `func_80099A34` (the value 0) and `func_80099A40` (the value 1). A float of the interrupt block.
    fn interrupt_value(&mut self, player: PlayerSlot, index: usize) -> f32;
    /// `func_800A32EC`. The kind of the hit.
    fn hit_kind(&mut self, player: PlayerSlot) -> u8;
    /// `func_800A32C4`. Where the hit came from.
    fn hit_origin(&mut self, player: PlayerSlot) -> Vec3;
    /// `_bareact_entrypoint_1`. Picks the reaction table's first entry of a hit kind (the reaction
    /// stays when none matches; [`reaction::HitReaction::select`]).
    fn select_hit_reaction(&mut self, player: PlayerSlot, kind: i32);
    /// `_bareact_entrypoint_2`. The class of the picked reaction (panics when none was picked).
    fn hit_reaction_class(&mut self, player: PlayerSlot) -> u8;
    /// `_bareact_entrypoint_3`. The vertical speed of the picked reaction.
    fn hit_reaction_vertical_speed(&mut self, player: PlayerSlot) -> f32;
    /// `_bareact_entrypoint_4`. The horizontal speed of the picked reaction.
    fn hit_reaction_horizontal_speed(&mut self, player: PlayerSlot) -> f32;
    /// `_bareact_entrypoint_5`. The gravity of the picked reaction.
    fn hit_reaction_gravity(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009C128`. Where the player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009D9D4` (the first list) and `func_8009DA40` (the second). The next step sound.
    fn play_step_sound(&mut self, player: PlayerSlot, second_list: bool);
    /// `func_8009514C`. Closes the player's eyes.
    fn close_eyes(&mut self, player: PlayerSlot);
    /// `func_800951B4`. Opens the player's eyes.
    fn open_eyes(&mut self, player: PlayerSlot);
    /// `func_8009BD88`. Makes the player invulnerable for a short time.
    fn make_invulnerable_briefly(&mut self, player: PlayerSlot);
    /// `func_8008E944`. Takes the player's marker out of the collisions.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. Puts the player's marker back into the collisions.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8009FFD8`. Sets the animation's, the yaw's, the turn's and the physics' mode at once.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `baphysics_set_type`. Changes the integrator.
    fn set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
    /// `func_800931AC`. Chooses how the drawn yaw follows the player's.
    fn set_model_facing(&mut self, player: PlayerSlot, facing: i32);
    /// `func_80092BE8`. The yaw the model is drawn at.
    fn drawn_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009328C`. Sets the yaw the model is drawn at.
    fn set_drawn_yaw(&mut self, player: PlayerSlot, yaw: f32);
    /// `player_isStable`. Whether the player stands firm.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `bastick_distance`. The stick's distance from the centre.
    fn stick_distance(&mut self, player: PlayerSlot) -> f32;
    /// `func_8010114C`. Sends a message to a marker's actor.
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32);
    /// `baanim_playForDuration_once`. Plays an animation once over a duration.
    fn play_animation_once(&mut self, player: PlayerSlot, animation: i32, duration: f32);
    /// The primary controller's restart the knockback's animation makes: `anctrl_reset`,
    /// `anctrl_setIndex`, `anctrl_setDuration`, `anctrl_setSubrange` (0 to `end`),
    /// `anctrl_setPlaybackType` (once), `anctrl_start`.
    fn start_animation_over(&mut self, player: PlayerSlot, animation: i32, duration: f32, end: f32);
    /// `baanim_setEndAndDuration`. Sets the end of the animation's range and its duration.
    fn set_animation_end_and_duration(&mut self, player: PlayerSlot, end: f32, duration: f32);
    /// `baanim_isStopped`. Whether the animation has stopped.
    fn animation_stopped(&mut self, player: PlayerSlot) -> bool;
    /// `baanim_isAt`. Whether the animation's time has passed a point.
    fn animation_passed(&mut self, player: PlayerSlot, time: f32) -> bool;
    /// `_bafpctrl_entrypoint_4`. The first-person control's mode.
    fn first_person_mode(&mut self, player: PlayerSlot) -> i32;
    /// `_ncba1p_entrypoint_4(func_800A4CA8(player), flag)`. Tells the first-person camera.
    fn set_first_person_camera(&mut self, player: PlayerSlot, flag: i32);
}

/// Stores the phase; the phase 1 also puts the marker back into the collisions
/// (`func_80800008_babounce`).
#[doc(alias = "func_80800008_babounce")]
pub fn set_knockback_phase<W: KnockbackWorld>(
    world: &mut W,
    player: PlayerSlot,
    phase: KnockbackPhase,
) {
    world.player_mut(player).knockback.phase = phase;
    if phase == KnockbackPhase::DONE {
        world.enable_marker_collision(player);
    }
}

/// Whether the hit reaction is of the class 2 (`babounce_entrypoint_2`).
///
/// # Panics
///
/// "no hit reaction" before a kind has matched.
#[doc(alias = "babounce_entrypoint_2")]
#[doc(alias = "_babounce_entrypoint_2")]
pub fn knocked_into_air<W: KnockbackWorld>(world: &mut W, player: PlayerSlot) -> bool {
    world.hit_reaction_class(player) == 2
}

/// Ends the knockback: the velocity stops after a throw, a mode 1 opens the eyes and makes the
/// player invulnerable for a moment, gravity and terminal speed are restored, the marker collides
/// again and the attacker is told (`babounce_entrypoint_3`).
#[doc(alias = "babounce_entrypoint_3")]
#[doc(alias = "_babounce_entrypoint_3")]
pub fn end_knockback<W: KnockbackWorld>(world: &mut W, player: PlayerSlot) {
    let knockback = world.player(player).knockback;
    if knockback.phase == KnockbackPhase::THROWN {
        world.player_mut(player).physics.set_velocity(None);
    }
    if knockback.mode == 1 {
        world.open_eyes(player);
        world.make_invulnerable_briefly(player);
    }
    let physics = &mut world.player_mut(player).physics;
    physics.set_gravity(knockback.saved_gravity);
    physics.set_terminal_velocity(knockback.saved_terminal);
    world.enable_marker_collision(player);
    if let Some(attacker) = world.player(player).knockback.attacker {
        world.send_to_marker(attacker, ATTACKER_RELEASED, 0);
        world.player_mut(player).knockback.attacker = None;
    }
}

/// Starts the knockback (`babounce_entrypoint_4`): saves gravity and terminal speed, makes the
/// noises of the mode (1: the step sound unless the hit is of the kind 3, and the eyes shut; 2: the
/// second step sound; other: none), picks the reaction of the interrupt's kind, and then throws the
/// player to the attacker's point (reaction kinds 0xE and 0x10) or pushes it away. `mode` is stored
/// as its low byte.
///
/// # Panics
///
/// "no hit reaction" when the interrupt's kind matches no entry and none matched before (a
/// push reads the entry).
#[doc(alias = "babounce_entrypoint_4")]
#[doc(alias = "_babounce_entrypoint_4")]
pub fn start_knockback<W: KnockbackWorld>(world: &mut W, player: PlayerSlot, mode: i32) {
    let block = world.player_mut(player);
    let (gravity, terminal) = (block.physics.gravity(), block.physics.terminal_velocity());
    block.knockback.saved_gravity = gravity;
    block.knockback.saved_terminal = terminal;
    block.knockback.attacker = None;
    block.knockback.mode = mode as u8;
    match mode {
        1 => {
            if world.hit_kind(player) != 3 {
                world.play_step_sound(player, false);
            }
            world.close_eyes(player);
        }
        2 => world.play_step_sound(player, true),
        _ => {}
    }
    let kind = world.interrupt_word(player, 0);
    world.select_hit_reaction(player, kind);
    let knockback = &mut world.player_mut(player).knockback;
    knockback.duration = 1.2;
    knockback.landing_duration = 1.4;
    let origin = world.hit_origin(player);
    let position = world.player_position(player);
    let yaw = yaw_towards_point(&origin, &position).unwrap_or(0.0);
    if kind == 0xE || kind == 0x10 {
        throw_to_point(world, player, &origin, &position, yaw);
    } else {
        push_away(world, player, yaw);
    }
    let gravity = world.player(player).knockback.gravity;
    let block = world.player_mut(player);
    block.physics.set_gravity(gravity);
    reset_terminal_velocity(world, player);
    world.player_mut(player).yaw.apply_ideal();
    world.disable_marker_collision(player);
}

/// The arc of [`start_knockback`]: throws the player to the attacker's point in the time a fall from
/// its height needs at the interrupt's speed and gravity.
fn throw_to_point<W: KnockbackWorld>(
    world: &mut W,
    player: PlayerSlot,
    origin: &Vec3,
    position: &Vec3,
    yaw: f32,
) {
    set_knockback_phase(world, player, KnockbackPhase::THROWN);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode::FALL,
    );
    world
        .player_mut(player)
        .yaw
        .set_ideal(normalize_degrees(yaw));
    let gravity = world.interrupt_value(player, 1);
    world.player_mut(player).knockback.gravity = gravity;
    let speed = world.interrupt_value(player, 0);
    let time = fall_time(position.y, origin.y, speed, gravity);
    let mut velocity = Vec3::ZERO;
    vec3::subtract(&mut velocity, origin, position);
    velocity.x /= time;
    velocity.z /= time;
    velocity.y = speed;
    let block = world.player_mut(player);
    block.knockback.flight_time = time;
    block.physics.set_velocity(Some(&velocity));
    block.step_timers.set(FLIGHT_TIMER, time);
}

/// The push of [`start_knockback`]: away from the attacker at the reaction's speeds; the class 2 also
/// takes the stick's physics.
fn push_away<W: KnockbackWorld>(world: &mut W, player: PlayerSlot, yaw: f32) {
    set_knockback_phase(world, player, KnockbackPhase::PUSHED);
    world
        .player_mut(player)
        .yaw
        .set_ideal(normalize_degrees(yaw + 180.0));
    let horizontal = world.hit_reaction_horizontal_speed(player);
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_speed(horizontal);
    physics.set_target_yaw(yaw);
    let target = physics.target_speed();
    physics.set_horizontal_velocity(yaw, target);
    let vertical = world.hit_reaction_vertical_speed(player);
    world
        .player_mut(player)
        .physics
        .set_vertical_velocity(vertical);
    let gravity = world.hit_reaction_gravity(player);
    world.player_mut(player).knockback.gravity = gravity;
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode::WALK_KEEP_TARGET,
    );
    if knocked_into_air(world, player) {
        world.set_physics_mode(player, PlayerPhysicsMode::WALK_BY_STICK);
    }
}

/// Plays the knockback's animation over its range from 0 to `range_end`: the duration is the flight
/// time spread over the range after a throw, else the stored one (`babounce_entrypoint_5`).
#[doc(alias = "babounce_entrypoint_5")]
#[doc(alias = "_babounce_entrypoint_5")]
pub fn play_knockback_animation<W: KnockbackWorld>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    range_end: f32,
) {
    let knockback = world.player(player).knockback;
    let duration = if knockback.phase == KnockbackPhase::THROWN {
        knockback.flight_time * (1.0 / range_end)
    } else {
        knockback.duration
    };
    world.start_animation_over(player, animation, duration, range_end);
}

/// Stores the two durations and plays the animation (`babounce_entrypoint_6`).
#[doc(alias = "babounce_entrypoint_6")]
#[doc(alias = "_babounce_entrypoint_6")]
pub fn play_knockback_animation_with<W: KnockbackWorld>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    range_end: f32,
    duration: f32,
    landing_duration: f32,
) {
    let knockback = &mut world.player_mut(player).knockback;
    knockback.duration = duration;
    knockback.landing_duration = landing_duration;
    play_knockback_animation(world, player, animation, range_end);
}

/// One step of the knockback (`babounce_entrypoint_8`): 1 when the flight or the push has just
/// ended (the horizontal motion stops and the phase becomes 1), 2 once the phase is 1, else 0.
#[doc(alias = "babounce_entrypoint_8")]
#[doc(alias = "_babounce_entrypoint_8")]
pub fn knockback_step<W: KnockbackWorld>(world: &mut W, player: PlayerSlot) -> i32 {
    match world.player(player).knockback.phase {
        KnockbackPhase::THROWN => {
            let delta = world.frame_delta();
            let block = world.player_mut(player);
            if block.step_timers.count_down(FLIGHT_TIMER, delta) {
                let mut velocity = block.physics.velocity();
                velocity.x = 0.0;
                velocity.z = 0.0;
                block.physics.set_velocity(Some(&velocity));
                block.physics.set_target_speed(0.0);
                set_knockback_phase(world, player, KnockbackPhase::DONE);
                return 1;
            }
            0
        }
        KnockbackPhase::PUSHED => {
            if world.is_stable(player) {
                world.player_mut(player).physics.set_target_speed(0.0);
                set_knockback_phase(world, player, KnockbackPhase::DONE);
                return 1;
            }
            0
        }
        KnockbackPhase::DONE => 2,
        _ => 0,
    }
}

/// Whether the landing is over (`babounce_entrypoint_9`): the step that ends the flight starts the
/// landing animation; at phase 1 it is over when the animation has stopped or the stick moves.
#[doc(alias = "babounce_entrypoint_9")]
#[doc(alias = "_babounce_entrypoint_9")]
pub fn knockback_done<W: KnockbackWorld>(world: &mut W, player: PlayerSlot) -> bool {
    match knockback_step(world, player) {
        1 => {
            let landing = world.player(player).knockback.landing_duration;
            world.set_animation_end_and_duration(player, 1.0, landing);
            false
        }
        2 => world.animation_stopped(player) || world.stick_distance(player) != 0.0,
        _ => false,
    }
}

/// Whether the step has just landed the player (`babounce_entrypoint_10`).
#[doc(alias = "babounce_entrypoint_10")]
#[doc(alias = "_babounce_entrypoint_10")]
pub fn knockback_landed<W: KnockbackWorld>(world: &mut W, player: PlayerSlot) -> bool {
    knockback_step(world, player) == 1
}
