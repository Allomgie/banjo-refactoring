//! `actors::player::states::kazooie::glide` (TU `bs/kaz/glide.c`, overlay `bskazglide`): Kazooie's
//! glide when she is alone. Five states: the glide (0xBE), the knock-back while gliding (0x15B),
//! the feathery flap (0x15C), the locked glide (0x18D) and the glide's drone (0x18E); plan
//! `4d/s3/kazooie_glide.md`.
//!
//! The glide, the knock-back, the locked glide and the drone share a session, keyed on the state
//! trait [`StateTraits::KAZOOIE_GLIDE`] instead of a class ([`enter_glide_session`],
//! [`leave_glide_session`]): when the state before (after) is not one of the glide's, the flight
//! helpers, the glide's physics, collision and camera are set up (put back), and "Kazooie alone"
//! is entered (left). The feathery flap is outside the session: it enters and leaves Kazooie's
//! state itself and only resets gravity and terminal velocity.
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; a hook takes the world and the
//!   slot. The state table's five rows are the five getters `*_hook`.
//! - The calls into other units' functions are the methods of [`KazooieGlideServices`], one per
//!   original callee (the oracle stubs each at its address); the methods of the player's own blocks
//!   (the physics, the yaw, the pitch, the roll, the flags, the step timers, the animation, the
//!   scratch bytes); the flight's helpers of 4c-4 (steering, pitch by the stick, the wing sound,
//!   the physics) are services too are called directly.
//! - The two exit hooks of the table (`func_8080022C`, `func_80800944`) call only the session's end
//!   and are one function, [`glide_exit`], with both aliases (plan F5).
//! - The two queued requests of the glide's update live in the first two bytes of the player's
//!   scratch block (+0x15C, +0x15D; plan T1): [`flap_queued`], [`wing_whack_queued`] and
//!   [`set_queued`] name them.
//! - The knock-back's yaw: [`yaw_towards_point`] returns `None` where the original stores 0.0
//!   (bt_core's documented reading); the hook uses 0.0 then.
//! - The glide's update counts the timer down first and tests "done" as the timer being exactly 0
//!   afterwards (a timer that was 0 already is done as well).
//! - The glide states' ids that no other family names are declared in [`glide_ids`] (plan N1, a
//!   proposal to 4c-3's block).

use super::ids::{
    FALL_INTO_WATER, FEATHERY_FLAP, KAZOOIE_AIR_WING_WHACK, KAZOOIE_FALL, KAZOOIE_GLIDE,
    KAZOOIE_IDLE,
};
use super::walk::apply_kazooie_walk_speed;
use super::{
    KazooieBounds, KazooieServices, enter_kazooie_state, hook_of, leave_kazooie_state, released,
    wants,
};
use crate::actors::player::input::Intent;
use crate::actors::player::state_machine::answers::HitOrigin;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateHook, StateScript, StateTraits, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;

/// The states of the glide that no other family names (the numbers are the original's).
pub mod glide_ids {
    use crate::actors::player::PlayerStateId;

    /// 0x15B: the knock-back while gliding.
    pub const KAZOOIE_GLIDE_KNOCKBACK: PlayerStateId = PlayerStateId(0x15B);
    /// 0x18D: the locked glide.
    pub const KAZOOIE_GLIDE_LOCKED: PlayerStateId = PlayerStateId(0x18D);
    /// 0x18E: the glide's drone.
    pub const KAZOOIE_GLIDE_DRONE: PlayerStateId = PlayerStateId(0x18E);
}

use glide_ids::KAZOOIE_GLIDE_KNOCKBACK;

/// The animation of the glide and the locked glide (asset 0x13D).
const GLIDE_ANIMATION: i32 = 0x13D;
/// The animation of the feathery flap (asset 0x13E).
const FLAP_ANIMATION: i32 = 0x13E;
/// The animation of the knock-back (asset 0x11C).
const KNOCKBACK_ANIMATION: i32 = 0x11C;

/// The step timer the glide's delay and the flap's descent run on.
const STATE_TIMER: StepTimerId = StepTimerId(0);

/// The flag that holds the glide still (the hover; the glide's enter reads it).
const HOVER: PlayerFlagId = PlayerFlagId(9);

/// The interrupt reply of the states that took an interrupt on themselves (the original passes a
/// literal 2).
const TAKEN: InterruptReply = InterruptReply(2);

/// What the glide's states ask of other owners' code, one method per original callee (the oracle
/// stubs each at its address; plan `s3/kazooie_glide` §9). A new narrow trait (note 12): the
/// concrete world forwards each method to its owner's function.
pub trait KazooieGlideServices {
    /// The core's random generator (`EngineWorld::rng_mut`; the draw of `func_800DC178`).
    fn glide_rng_mut(&mut self) -> &mut Rng;
    /// `baphysics_reset_terminal_velocity`. The terminal velocity back to its default.
    fn glide_reset_terminal_velocity(&mut self, player: PlayerSlot);
    /// `func_80093360`. Sets the height the model is lifted by.
    fn glide_set_offset_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_800961AC`. Sets the collision's mode.
    fn glide_set_collision_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800959C8`. Sets the collision's lift and radius.
    fn glide_set_collision_size(&mut self, player: PlayerSlot, lift: f32, radius: f32);
    /// `func_80095A40`. Gives the collision its default size back.
    fn glide_reset_collision_size(&mut self, player: PlayerSlot);
    /// `func_800A4DA4`. Forces the camera into a mode.
    fn glide_force_camera(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A4E30`. Gives the camera back.
    fn glide_clear_forced_camera(&mut self, player: PlayerSlot);
    /// `_bafly_entrypoint_5`. Starts the flight's helpers (the flight block and the wing sound).
    fn glide_start_flight(&mut self, player: PlayerSlot);
    /// `_bafly_entrypoint_7`. Stores the flight's fast flag as it comes.
    fn glide_set_fast(&mut self, player: PlayerSlot, value: u8);
    /// `_bafly_entrypoint_9`. Steers the flight by the stick.
    fn glide_steer_flight(&mut self, player: PlayerSlot);
    /// `_bafly_entrypoint_10`. The stick's y sets the pitch: down goes towards 360 from `down`, up
    /// goes from 0 to `up`.
    fn glide_pitch_by_stick(&mut self, player: PlayerSlot, down: f32, up: f32);
    /// `_bafly_entrypoint_4`. Stops the wing sound.
    fn glide_stop_wing_sound(&mut self, player: PlayerSlot);
    /// `_bafly_entrypoint_11`. Updates the wing sound by the flight's speed.
    fn glide_update_wing_sound(&mut self, player: PlayerSlot);
    /// `_bafly_entrypoint_8`. The flight's physics by the pitch against two limits (the original's
    /// seven arguments in order).
    #[allow(clippy::too_many_arguments)]
    fn glide_flight_physics(
        &mut self,
        player: PlayerSlot,
        upper: f32,
        lower: f32,
        speed: f32,
        gravity: f32,
        terminal: f32,
        top_gravity: f32,
        top_terminal: f32,
    );
    /// `func_8009630C`. How high the player is above the higher of the floor and the water.
    fn glide_height_above_floor_or_water(&mut self, player: PlayerSlot) -> f32;
    /// `func_800995B8`. Stores where the last hit came from.
    fn glide_set_hit_origin(&mut self, player: PlayerSlot, origin: HitOrigin);
    /// `func_800A32C4`. Where the last hit came from.
    fn glide_hit_origin(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009C128`. Where the player is.
    fn glide_player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009D9D4`. The next sound of the first list of step sounds.
    fn glide_play_step_sound(&mut self, player: PlayerSlot);
    /// `func_8009BC34`. The gravity and the terminal velocity back to their defaults.
    fn glide_reset_fall_limits(&mut self, player: PlayerSlot);
    /// `func_8009BD88`. Makes the player invulnerable for a short time.
    fn glide_make_invulnerable_briefly(&mut self, player: PlayerSlot);
    /// `func_8009DF94`. A sound on the effect source at a pitch and a volume.
    fn glide_play_effect_with_volume(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch: f32,
        volume: i32,
    );
}

/// The bound of the glide's states.
pub trait KazooieGlideBounds: KazooieBounds + KazooieGlideServices {}

impl<W> KazooieGlideBounds for W where W: KazooieBounds + KazooieGlideServices {}

// ------------------------------------------------------------------ the queued requests (T1)

/// Whether the glide queued a feathery flap (T1, +0x15C).
#[must_use]
pub fn flap_queued<W: KazooieGlideBounds>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).scratch.byte(0) != 0
}

/// Whether the glide queued a wing whack (T1, +0x15D).
#[must_use]
pub fn wing_whack_queued<W: KazooieGlideBounds>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).scratch.byte(1) != 0
}

/// Stores the two queued requests (the writers store 0 and 1).
pub fn set_queued<W: KazooieGlideBounds>(
    world: &mut W,
    player: PlayerSlot,
    flap: bool,
    wing_whack: bool,
) {
    let scratch = &mut world.player_mut(player).scratch;
    scratch.set_byte(0, u8::from(flap));
    scratch.set_byte(1, u8::from(wing_whack));
}

// ------------------------------------------------------------------------- the session

/// F1. The glide session's end (`func_80800000_bskazglide`): unless the state after is one of the
/// glide's, gravity and terminal velocity are put back, the model's lift, the level, the yaw's mode,
/// the collision's size and mode and the camera too, the wing sound stops and Kazooie's state is
/// left.
#[doc(alias = "func_80800000_bskazglide")]
pub fn leave_glide_session<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .next_has(table, StateTraits::KAZOOIE_GLIDE)
    {
        return;
    }
    KazooieServices::reset_gravity(world, player);
    world.glide_reset_terminal_velocity(player);
    world.glide_set_offset_height(player, 0.0);
    let block = world.player_mut(player);
    block.level_out();
    block.yaw.set_update_mode(YawUpdateMode(1));
    world.glide_reset_collision_size(player);
    world.glide_set_collision_mode(player, 1);
    world.glide_clear_forced_camera(player);
    world.glide_stop_wing_sound(player);
    leave_kazooie_state(world, player);
}

/// F2. The glide session's start (`func_80800090_bskazglide`): unless the state before was one of
/// the glide's, Kazooie's state is entered, the flight starts, and the model's lift, the yaw's,
/// the roll's and the pitch's rates, gravity, terminal velocity, the collision's size and mode and
/// the camera are set; the two flags of the last flap and peck are cleared.
#[doc(alias = "func_80800090_bskazglide")]
pub fn enter_glide_session<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .previous_has(table, StateTraits::KAZOOIE_GLIDE)
    {
        return;
    }
    enter_kazooie_state(world, player);
    world.glide_start_flight(player);
    world.glide_set_fast(player, 0);
    world.glide_set_offset_height(player, 60.0);
    let block = world.player_mut(player);
    block.yaw.set_update_mode(YawUpdateMode(3));
    block.yaw.set_bounded_speed(500.0, 2.0);
    block.roll.set_rate(500.0, 2.0);
    block.pitch.set_rate(500.0, 1.2);
    block.physics.set_gravity(-300.0);
    block.physics.set_terminal_velocity(-50.0);
    world.glide_set_collision_size(player, 60.0, 45.0);
    world.glide_set_collision_mode(player, 4);
    world.glide_force_camera(player, 0x17);
    let flags = &mut world.player_mut(player).flags;
    flags.clear(PlayerFlagId::HAS_FLAPPED);
    flags.clear(PlayerFlagId::HAS_PECKED);
}

// ------------------------------------------------------------------------- the interrupts

/// F3. The interrupt of the glide and the locked glide (`func_80800184_bskazglide`): a push from a
/// point (0x23) stores the hit's origin, changes the state to the knock-back and replies 2 (in
/// this order); every other interrupt gets the default answer.
#[doc(alias = "func_80800184_bskazglide")]
pub fn glide_interrupt<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == InterruptId::PUSHED_FROM_POINT {
        world.glide_set_hit_origin(player, HitOrigin::Position);
        KazooieServices::set_state(world, player, KAZOOIE_GLIDE_KNOCKBACK);
        world.player_mut(player).state.set_reply(TAKEN);
        return;
    }
    StateAnswers::answer_interrupt(world, player);
}

/// F4. The interrupt of the knock-back (`func_808001E8_bskazglide`): a push from a point (0x23)
/// replies 2 and changes nothing else; every other interrupt gets the default answer.
#[doc(alias = "func_808001E8_bskazglide")]
pub fn knockback_interrupt<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == InterruptId::PUSHED_FROM_POINT {
        world.player_mut(player).state.set_reply(TAKEN);
        return;
    }
    StateAnswers::answer_interrupt(world, player);
}

/// The default answer of the family (the table entry `func_80099B94`, ported by 4c).
pub fn answer_interrupt_hook<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt(world, player);
}

/// The drone's interrupt (the table entry `_bsdrone_entrypoint_3`, s1/drone's stub).
pub fn glide_drone_interrupt<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_interrupt(world, player);
}

// ------------------------------------------------------------------------- the glide

/// F5. The exit of the glide and of the locked glide (`func_8080022C_bskazglide`,
/// `func_80800944_bskazglide`; byte-identical): the session's end.
#[doc(alias = "func_8080022C_bskazglide")]
#[doc(alias = "func_80800944_bskazglide")]
pub fn glide_exit<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    leave_glide_session(world, player);
}

/// F6. The glide's enter (`func_8080024C_bskazglide`): the session, the animation, the modes, the
/// speed (none while the hover flag is set, else 600), the vertical speed capped at 150 when the
/// player is lower than 100 above the floor or water or rises faster than 150, the timer set to
/// 0.38 and no request queued.
#[doc(alias = "func_8080024C_bskazglide")]
pub fn glide_enter<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    enter_glide_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, GLIDE_ANIMATION, 0.8);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(3),
    );
    let speed = if world.player(player).flags.get(HOVER) != 0 {
        0.0
    } else {
        600.0
    };
    world.player_mut(player).physics.set_target_speed(speed);
    let low = world.glide_height_above_floor_or_water(player) < 100.0;
    let fast = world.player(player).physics.vertical_velocity() > 150.0;
    if low || fast {
        world
            .player_mut(player)
            .physics
            .set_vertical_velocity(150.0);
    }
    world.player_mut(player).step_timers.set(STATE_TIMER, 0.38);
    set_queued(world, player, false, false);
}

/// F6. The glide's update (`func_80800364_bskazglide`): the timer counts down, the flight steers,
/// pitches, sounds and moves; about to land (or Z released once the timer is done) falls; once
/// the timer is done a flap (asked or queued) and then a wing whack (asked or queued, it wins)
/// are taken; before, each request queues itself and clears the other; water wins.
#[doc(alias = "func_80800364_bskazglide")]
pub fn glide_update<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let delta = KazooieServices::frame_delta(world);
    let timers = &mut world.player_mut(player).step_timers;
    timers.count_down(STATE_TIMER, delta);
    let done = timers.get(STATE_TIMER) == 0.0;
    world.glide_steer_flight(player);
    world.glide_pitch_by_stick(player, 300.0, 80.0);
    world.glide_update_wing_sound(player);
    world.glide_flight_physics(player, 300.0, 80.0, 600.0, -300.0, -50.0, -700.0, -1000.0);
    if KazooieServices::about_to_land(world, player, 40)
        || (released(world, player, ControllerButton::Z) && done)
    {
        next = KAZOOIE_FALL;
    }
    if done {
        if wants(world, player, Intent::FeatheryFlap) || flap_queued(world, player) {
            next = FEATHERY_FLAP;
        }
        if wants(world, player, Intent::WingWhack) || wing_whack_queued(world, player) {
            next = KAZOOIE_AIR_WING_WHACK;
        }
    } else {
        if wants(world, player, Intent::FeatheryFlap) {
            set_queued(world, player, true, false);
        }
        if wants(world, player, Intent::WingWhack) {
            set_queued(world, player, false, true);
        }
    }
    if KazooieServices::in_water(world, player) {
        next = FALL_INTO_WATER;
    }
    KazooieServices::set_state(world, player, next);
}

// ------------------------------------------------------------------------- the knock-back

/// F7. The knock-back's exit (`func_8080050C_bskazglide`): gravity and terminal velocity back, the
/// marker collidable again, a short invulnerability, the session's end.
#[doc(alias = "func_8080050C_bskazglide")]
pub fn knockback_exit<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    world.glide_reset_fall_limits(player);
    KazooieServices::enable_marker_collision(world, player);
    world.glide_make_invulnerable_briefly(player);
    leave_glide_session(world, player);
}

/// F7. The knock-back's enter (`func_80800544_bskazglide`): the session, the animation once, a
/// step sound; the player is turned away from the hit's origin by 180 degrees while the motion's
/// target yaw and velocity use the yaw from the origin to the player (pushed away, facing the
/// origin); then the modes, the launch (400 along the yaw, 800 up, gravity -1200, terminal
/// velocity -4000) and the marker out of the collisions.
#[doc(alias = "func_80800544_bskazglide")]
pub fn knockback_enter<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    enter_glide_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, KNOCKBACK_ANIMATION, 1.1);
    world.glide_play_step_sound(player);
    let at = world.glide_player_position(player);
    let from = world.glide_hit_origin(player);
    let yaw = yaw_towards_point(&from, &at).unwrap_or(0.0);
    let block = world.player_mut(player);
    block.yaw.set_ideal(normalize_degrees(yaw + 180.0));
    block.yaw.apply_ideal();
    block.physics.set_target_speed(400.0);
    block.physics.set_target_yaw(yaw);
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    let physics = &mut world.player_mut(player).physics;
    physics.set_vertical_velocity(800.0);
    physics.set_gravity(-1200.0);
    physics.set_terminal_velocity(-4000.0);
    KazooieServices::disable_marker_collision(world, player);
}

/// F7. The knock-back's update (`func_80800650_bskazglide`): the glide when the animation has
/// stopped, the land's idle when the player is stable (the last that holds wins).
#[doc(alias = "func_80800650_bskazglide")]
pub fn knockback_update<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_stopped() {
        next = KAZOOIE_GLIDE;
    }
    if KazooieServices::is_stable(world, player) {
        next = KAZOOIE_IDLE;
    }
    KazooieServices::set_state(world, player, next);
}

// ------------------------------------------------------------------- the feathery flap

/// F8. The feathery flap's exit (`func_808006BC_bskazglide`): gravity and terminal velocity back,
/// Kazooie's state left (the flap is outside the glide's session).
#[doc(alias = "func_808006BC_bskazglide")]
pub fn feathery_flap_exit<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::reset_gravity(world, player);
    world.glide_reset_terminal_velocity(player);
    leave_kazooie_state(world, player);
}

/// F8. The feathery flap's enter (`func_808006EC_bskazglide`): Kazooie's state, the loop, the
/// modes, gravity -1100, no vertical speed, the timer set to 1.7 and the flag of the last flap.
#[doc(alias = "func_808006EC_bskazglide")]
pub fn feathery_flap_enter<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, FLAP_ANIMATION, 0.4);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.physics.set_gravity(-1100.0);
    block.physics.set_vertical_velocity(0.0);
    block.step_timers.set(STATE_TIMER, 1.7);
    block.flags.set(PlayerFlagId::HAS_FLAPPED);
}

/// F8. The feathery flap's update (`func_80800780_bskazglide`): the walk's speed, the timer down;
/// the terminal velocity (-1000 to -10) and the animation's duration (0.7 to 0.2) follow the time
/// left over 0 to 1.2; the animation's points 0.65 and 0.72 each draw one pitch and play a sound;
/// the fall when less than 1.2 is left and A is released or when about to land, the wing whack
/// when asked, the water last.
#[doc(alias = "func_80800780_bskazglide")]
pub fn feathery_flap_update<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_kazooie_walk_speed(world, player);
    let delta = KazooieServices::frame_delta(world);
    let block = world.player_mut(player);
    block.step_timers.count_down(STATE_TIMER, delta);
    let time_left = block.step_timers.get(STATE_TIMER);
    block
        .physics
        .set_terminal_velocity(remap_clamped(time_left, 0.0, 1.2, -1000.0, -10.0));
    block
        .animation
        .controller_mut()
        .set_duration(remap_clamped(time_left, 0.0, 1.2, 0.7, 0.2));
    if world.player(player).animation.is_at(0.65) {
        let pitch = world.glide_rng_mut().next_float_in(0.92, 1.08);
        world.glide_play_effect_with_volume(player, 0x3FF, pitch, 9000);
    }
    if world.player(player).animation.is_at(0.72) {
        let pitch = world.glide_rng_mut().next_float_in(0.95, 1.05);
        KazooieServices::play_voice_with_volume(world, player, 0x4431, pitch, 17000);
    }
    if time_left < 1.2 && released(world, player, ControllerButton::A) {
        next = KAZOOIE_FALL;
    }
    if KazooieServices::about_to_land(world, player, 40) {
        next = KAZOOIE_FALL;
    }
    if wants(world, player, Intent::WingWhack) {
        next = KAZOOIE_AIR_WING_WHACK;
    }
    if KazooieServices::in_water(world, player) {
        next = FALL_INTO_WATER;
    }
    KazooieServices::set_state(world, player, next);
}

// ------------------------------------------------------------------ the locked glide

/// F9. The locked glide's enter (`func_80800964_bskazglide`): the session, the glide's animation,
/// the modes with the physics frozen (7).
#[doc(alias = "func_80800964_bskazglide")]
pub fn glide_locked_enter<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    enter_glide_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, GLIDE_ANIMATION, 0.8);
    KazooieServices::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(7),
    );
}

/// F9. The locked glide's update (`func_808009B4_bskazglide`): the glide once no control lock is
/// on the player.
#[doc(alias = "func_808009B4_bskazglide")]
pub fn glide_locked_update<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if !world.player(player).is_locked() {
        next = KAZOOIE_GLIDE;
    }
    KazooieServices::set_state(world, player, next);
}

// ---------------------------------------------------------------------------- the drone

/// F10. The drone's exit (`func_80800A00_bskazglide`): the drone's exit, then the session's end.
#[doc(alias = "func_80800A00_bskazglide")]
pub fn glide_drone_exit<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_exit(world, player);
    leave_glide_session(world, player);
}

/// F10. The drone's enter (`func_80800A28_bskazglide`): the session, then the drone's enter.
#[doc(alias = "func_80800A28_bskazglide")]
pub fn glide_drone_enter<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    enter_glide_session(world, player);
    KazooieServices::drone_enter(world, player);
}

/// F10. The drone's update (`func_80800A50_bskazglide`): the drone's frame.
#[doc(alias = "func_80800A50_bskazglide")]
pub fn glide_drone_update<W: KazooieGlideBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_update(world, player);
}

// ---------------------------------------------------------------------------- the getters

/// The glide's row of the state table (`D_80800AB0_bskazglide`, `bskazglide_entrypoint_0`).
#[doc(alias = "bskazglide_entrypoint_0")]
#[doc(alias = "_bskazglide_entrypoint_0")]
#[must_use]
pub fn glide_hook<W: KazooieGlideBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        glide_exit::<W>,
        glide_enter::<W>,
        glide_update::<W>,
        glide_interrupt::<W>,
    )
}

/// The knock-back's row of the state table (`D_80800AC0_bskazglide`, `bskazglide_entrypoint_1`).
#[doc(alias = "bskazglide_entrypoint_1")]
#[doc(alias = "_bskazglide_entrypoint_1")]
#[must_use]
pub fn knockback_hook<W: KazooieGlideBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        knockback_exit::<W>,
        knockback_enter::<W>,
        knockback_update::<W>,
        knockback_interrupt::<W>,
    )
}

/// The feathery flap's row of the state table (`D_80800AD0_bskazglide`,
/// `bskazglide_entrypoint_2`).
#[doc(alias = "bskazglide_entrypoint_2")]
#[doc(alias = "_bskazglide_entrypoint_2")]
#[must_use]
pub fn feathery_flap_hook<W: KazooieGlideBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        feathery_flap_exit::<W>,
        feathery_flap_enter::<W>,
        feathery_flap_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The locked glide's row of the state table (`D_80800AE0_bskazglide`,
/// `bskazglide_entrypoint_3`).
#[doc(alias = "bskazglide_entrypoint_3")]
#[doc(alias = "_bskazglide_entrypoint_3")]
#[must_use]
pub fn glide_locked_hook<W: KazooieGlideBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        glide_exit::<W>,
        glide_locked_enter::<W>,
        glide_locked_update::<W>,
        glide_interrupt::<W>,
    )
}

/// The drone's row of the state table (`D_80800AF0_bskazglide`, `bskazglide_entrypoint_4`).
#[doc(alias = "bskazglide_entrypoint_4")]
#[doc(alias = "_bskazglide_entrypoint_4")]
#[must_use]
pub fn glide_drone_hook<W: KazooieGlideBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        glide_drone_exit::<W>,
        glide_drone_enter::<W>,
        glide_drone_update::<W>,
        glide_drone_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
