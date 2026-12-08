//! `actors::player::states::talon_trot::situations` (TU `bs/btrot.c`, entry points 28 to 39): the trot's
//! rest (0x79, wrapping the shared rest state), its knocked-back state (0x7B) and its drone (0x9A,
//! wrapping the shared drone state), each as `<state>_enter`, `_update`, `_exit` and the state table's
//! getter `<state>_hook`; plus [`play_trot_idle_loop`], the standing loop the rest's enter and the
//! standing state's enter both start.
//!
//! The shape is that of [`super::movement`]: one `set_state` at the end of each update (the original's
//! 0, [`PlayerStateId::NONE`], stays). What the states ask of other owners' code (the shared rest and
//! drone states, the hit reaction table, the position and the origin of the hit, the eyes, the marker's
//! collision, the brief invulnerability, one step sound) is the narrow trait [`TalonTrotSituations`]:
//! one method per original callee, so that the verification adapter answers each by a stub.
//!
//! Equivalence decisions:
//! - The calls without arguments (`func_80800538_bsbtrot()`, `func_808004B4_bsbtrot()`,
//!   `_bsdrone_entrypoint_0()` and the like in the K&R definitions) pass the player still in `$a0`:
//!   the port passes it.
//! - The knocked state's yaw (`func_800F1E6C`) has no value when the hit's origin lies over the player
//!   (the same x and z); the original then stores 0.0 in its out-parameter and the port takes
//!   `unwrap_or(0.0)` (the documentation of [`yaw_towards_point`]; not a deviation).

use super::movement::row;
use super::{
    TalonTrotBounds, enter_talon_trot_session, leave_talon_trot_session, trot_end_requested,
    update_turbo_floor,
};
use crate::actors::player::input::conditions::shoes_mode_is;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, ShoesMode, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;

/// The state a knocked-back trot goes to when its fall will hurt (row 0x3D).
const KNOCKED_FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);

impl PlayerStateId {
    /// The talon trot's rest (row 0x79).
    pub const TALON_TROT_REST: Self = Self(0x79);
    /// The talon trot's knocked-back state (row 0x7B).
    pub const TALON_TROT_KNOCKED: Self = Self(0x7B);
    /// The talon trot's drone (row 0x9A).
    pub const TALON_TROT_DRONE: Self = Self(0x9A);
}

/// What the trot's rest, knocked-back and drone states ask of other owners' code: one method per
/// original callee (the verification adapter answers each by a stub at the callee's address). A narrow
/// trait of this unit (note 12); the player's own blocks are used directly.
pub trait TalonTrotSituations {
    /// `_bsdrone_entrypoint_0`. The drone state's enter: the drone block is told the request is taken, then
    /// the mode's enter runs.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`. The drone state's update: the mode's update.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`. The drone state's exit: the mode's exit.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone state's interrupt: the mode's, if it has one.
    fn drone_interrupt(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_14`. The end of a family's rest state.
    fn leave_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_16`. The start of a family's rest state: the animation of the control lock in
    /// force, the modes, the stop, the turn to the lock's target.
    fn enter_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_18`. The start of a family's rest state without the animation.
    fn enter_rest_pose(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_20`. A frame of a family's rest state; `true` once no control lock is in force.
    fn update_rest(&mut self, player: PlayerSlot) -> bool;
    /// `_bsrest_entrypoint_13`. The state a rest ends in.
    fn state_after_rest(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_bareact_entrypoint_1`. Takes the hit reaction of the kind (the interrupt's first word).
    fn select_hit_reaction(&mut self, player: PlayerSlot, kind: i32);
    /// `_bareact_entrypoint_2`. The class of the hit reaction.
    fn hit_reaction_class(&mut self, player: PlayerSlot) -> i32;
    /// `_bareact_entrypoint_3`. The vertical speed of the hit reaction.
    fn hit_reaction_vertical_speed(&mut self, player: PlayerSlot) -> f32;
    /// `_bareact_entrypoint_4`. The horizontal speed of the hit reaction.
    fn hit_reaction_horizontal_speed(&mut self, player: PlayerSlot) -> f32;
    /// `_bareact_entrypoint_5`. The gravity of the hit reaction.
    fn hit_reaction_gravity(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009C128`. Where the player is.
    fn position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800A32C4`. Where the last hit came from.
    fn hit_origin(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009D89C`. The sound of the step cycle at a pitch.
    fn play_step_cycle(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_8008E944`. The marker's collision off.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. The marker's collision on.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8009514C`. Both eyes closed.
    fn close_eyes(&mut self, player: PlayerSlot);
    /// `func_800951B4`. Both eyes open.
    fn open_eyes(&mut self, player: PlayerSlot);
    /// `func_8009BD88`. Makes the player invulnerable for a short while.
    fn make_invulnerable_briefly(&mut self, player: PlayerSlot);
}

/// The bound of the trot's three situational states: the trot's own bound and their services.
pub trait TalonTrotSituationBounds: TalonTrotBounds + TalonTrotSituations {}

impl<W> TalonTrotSituationBounds for W where W: TalonTrotBounds + TalonTrotSituations {}

/// Starts the trot's standing loop by the shoes worn (no original of its own: the chain of the rest's
/// enter and of the standing state's enter): the springy step shoes' loop first, then the claw clamber
/// boots', else the plain one.
pub fn play_trot_idle_loop<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let (animation, duration) = if shoes_mode_is(world, player, ShoesMode::SPRINGY_STEP_SHOES) {
        (0x29B, 1.3)
    } else if shoes_mode_is(world, player, ShoesMode::CLAW_CLAMBER_BOOTS) {
        (0x86, 1.3)
    } else {
        (0x26, 1.2)
    };
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
}

// ------------------------------------------------------------------- the rest (0x79)

/// The rest's exit (`bsbtrot_entrypoint_28`): the shared rest's end, then the session's.
#[doc(alias = "bsbtrot_entrypoint_28")]
pub fn talon_trot_rest_exit<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_talon_trot_session(world, player);
}

/// The rest's enter (`bsbtrot_entrypoint_29`): the session, the shared rest's pose, the standing loop
/// by the shoes and the model's facing 2.
#[doc(alias = "bsbtrot_entrypoint_29")]
pub fn talon_trot_rest_enter<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_trot_session(world, player);
    world.enter_rest_pose(player);
    play_trot_idle_loop(world, player);
    world.player_mut(player).set_model_facing(2);
}

/// The rest's update (`bsbtrot_entrypoint_30`): the turbo floor and the floor's alignment; the end when
/// it was asked for, else the state the shared rest ends in once it is over.
#[doc(alias = "bsbtrot_entrypoint_30")]
pub fn talon_trot_rest_update<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_turbo_floor(world, player);
    world.align_to_floor(player);
    if trot_end_requested(&world.player(player).scratch) {
        next = PlayerStateId::TALON_TROT_END;
    } else if world.update_rest(player) {
        next = world.state_after_rest(player);
    }
    world.set_state(player, next);
}

/// The rest's row of the state table (`bsbtrot_entrypoint_31`): the interrupt is
/// [`talon_trot_rest_interrupt`](super::talon_trot_rest_interrupt).
#[doc(alias = "bsbtrot_entrypoint_31")]
pub fn talon_trot_rest_hook<W: TalonTrotSituationBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_rest_exit,
        talon_trot_rest_enter,
        talon_trot_rest_update,
        super::talon_trot_rest_interrupt,
    )
}

// ---------------------------------------------------------- knocked back (0x7B)

/// The knocked-back state's enter (`bsbtrot_entrypoint_32`): the hit reaction of the interrupt's kind,
/// the knock-back animation once, the step sound; the player turns its back to the hit's origin and is
/// pushed away at the reaction's speed (on the stick's physics for the class 2), up at the reaction's
/// vertical speed under its gravity; the marker's collision is off and the eyes shut.
#[doc(alias = "bsbtrot_entrypoint_32")]
pub fn talon_trot_knocked_enter<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_trot_session(world, player);
    let kind = world.player(player).interrupt.word(0);
    world.select_hit_reaction(player, kind);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, 0x66, 1.1);
    world.play_step_cycle(player, 1.0);
    let position = world.position(player);
    let origin = world.hit_origin(player);
    let yaw = yaw_towards_point(&origin, &position).unwrap_or(0.0);
    let block = world.player_mut(player);
    block.yaw.set_ideal(normalize_degrees(yaw + 180.0));
    block.yaw.apply_ideal();
    let speed = world.hit_reaction_horizontal_speed(player);
    let block = world.player_mut(player);
    block.physics.set_target_speed(speed);
    block.physics.set_target_yaw(yaw);
    let target = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, target);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    if world.hit_reaction_class(player) == 2 {
        world.set_physics_mode(player, PlayerPhysicsMode(6));
    }
    let vertical = world.hit_reaction_vertical_speed(player);
    world
        .player_mut(player)
        .physics
        .set_vertical_velocity(vertical);
    let gravity = world.hit_reaction_gravity(player);
    world.player_mut(player).physics.set_gravity(gravity);
    world.disable_marker_collision(player);
    world.close_eyes(player);
}

/// The knocked-back state's update (`bsbtrot_entrypoint_33`): the class 2 steers on the stick's speed;
/// the eyes open at 0.3 of the animation; the fall damage, the standing state once the player is stable
/// and the animation over, the water once the controller has stopped in it (the last that applies wins).
#[doc(alias = "bsbtrot_entrypoint_33")]
pub fn talon_trot_knocked_update<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.hit_reaction_class(player) == 2 {
        super::apply_trot_speed(world, player);
    }
    if world.player(player).animation.is_at(0.3) {
        world.open_eyes(player);
    }
    if world.will_take_fall_damage(player) {
        next = KNOCKED_FALL_DAMAGE_STATE;
    }
    if world.is_stable(player) && world.player(player).animation.is_stopped() {
        next = PlayerStateId::TALON_TROT_IDLE;
    }
    if world.player(player).animation.controller().is_stopped() && world.in_water(player) {
        next = PlayerStateId::SWIM;
    }
    world.set_state(player, next);
}

/// The knocked-back state's exit (`bsbtrot_entrypoint_34`, K&R): the brief invulnerability, the gravity
/// back to the default, the marker's collision on, the eyes open, the session's end.
#[doc(alias = "bsbtrot_entrypoint_34")]
pub fn talon_trot_knocked_exit<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    world.make_invulnerable_briefly(player);
    world.reset_gravity(player);
    world.enable_marker_collision(player);
    world.open_eyes(player);
    leave_talon_trot_session(world, player);
}

/// The knocked-back state's row (`bsbtrot_entrypoint_35`): the interrupt is the shared answer.
#[doc(alias = "bsbtrot_entrypoint_35")]
pub fn talon_trot_knocked_hook<W: TalonTrotSituationBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_knocked_exit,
        talon_trot_knocked_enter,
        talon_trot_knocked_update,
        talon_trot_knocked_interrupt,
    )
}

/// The knocked-back state's interrupt hook: the table's entry is the shared answer (`func_80099B94`).
pub fn talon_trot_knocked_interrupt<W: TalonTrotSituationBounds>(
    world: &mut W,
    player: PlayerSlot,
) {
    world.answer_interrupt(player);
}

// ------------------------------------------------------------------ the drone (0x9A)

/// The drone's enter (`bsbtrot_entrypoint_36`): the turbo floor, the session, the shared drone's enter.
#[doc(alias = "bsbtrot_entrypoint_36")]
pub fn talon_trot_drone_enter<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    update_turbo_floor(world, player);
    enter_talon_trot_session(world, player);
    world.drone_enter(player);
}

/// The drone's update (`bsbtrot_entrypoint_37`): the shared drone's update, then the turbo floor.
#[doc(alias = "bsbtrot_entrypoint_37")]
pub fn talon_trot_drone_update<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
    update_turbo_floor(world, player);
}

/// The drone's exit (`bsbtrot_entrypoint_38`): the shared drone's exit, then the session's end.
#[doc(alias = "bsbtrot_entrypoint_38")]
pub fn talon_trot_drone_exit<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_talon_trot_session(world, player);
}

/// The drone's row (`bsbtrot_entrypoint_39`): the interrupt is the shared drone's
/// ([`talon_trot_drone_interrupt`]).
#[doc(alias = "bsbtrot_entrypoint_39")]
pub fn talon_trot_drone_hook<W: TalonTrotSituationBounds>(
    script: StateScript,
) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_drone_exit,
        talon_trot_drone_enter,
        talon_trot_drone_update,
        talon_trot_drone_interrupt,
    )
}

/// The drone's interrupt hook: the table's entry is the shared drone's (`_bsdrone_entrypoint_3`).
pub fn talon_trot_drone_interrupt<W: TalonTrotSituationBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}

#[cfg(test)]
#[path = "situations_tests.rs"]
mod tests;
