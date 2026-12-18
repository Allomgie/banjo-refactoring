//! `actors::player::states::swim` (TU `bs/swim.c`, overlay `bsswim`): Banjo and Kazooie on the
//! water's surface. Four states: treading water ([`PlayerStateId::SWIM`], 0x2D), paddling
//! ([`ids::SWIM_PADDLE`], 0x2E), resting in water ([`ids::SWIM_REST`], 0x77) and the drone in water
//! ([`ids::SWIM_DRONE`], 0x96); plan `4d/s3/swim.md`.
//!
//! Every state sets the water's physics up around itself ([`enter_water`], [`leave_water`]): when
//! the state before (after) is not one of the water's (trait 1, [`StateTraits::IN_WATER`]),
//! gravity, terminal velocity, the stick's zones and the collision mode are set (put back) and the
//! backpack hangs as the pair is split or not. The rest and the drone wrap the shared states of
//! group S1 (`enter_rest`, `update_rest`, `leave_rest`, `state_after_rest` and the drone's four
//! hooks), which are methods of [`KazooieServices`] (as in `kazooie::swim`).
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; a hook takes the world and the
//!   slot. The state table's four hooks are the four getters `*_hook`.
//! - The K&R calls without an argument (`func_80800000_bsswim`, the water's exit called by the
//!   hooks, `baanim_getAnimCtrlPtr()`, the rest's and the drone's hooks) still find the player in
//!   the argument register: the port passes it (category D).
//! - Float bit patterns the original passes as integer words (gravity, terminal velocity, the
//!   zones' limits) are the floats they name.
//! - The treading cycles through ten animations of a table of the overlay's data
//!   (`D_80800B90_bsswim`, ROM content: [`TreadAnimations`], reached through the narrow trait
//!   [`SwimTablesWorld`]; no value of it is written in the code). The cycle's position is the
//!   first word of the player's scratch block (+0x15C).
//! - The calls into other owners' functions that need more than the player's blocks are the
//!   methods of the narrow trait [`SwimSurfaceServices`], one per original callee (the oracle
//!   stubs each at its address); the `surface_*` names keep a world that implements other units'
//!   traits free of ambiguity.
//! - The breath bubble ([`spawn_breath_bubble`]) is also the code of `func_80800000_bsmumswim`
//!   (Mumbo's idle), which calls it directly under the narrow bound [`BreathBubbleBounds`].
//! - The paddle's speed ([`set_paddle_speed`]) is not Kazooie's: its upper limit is another one.

use super::banjo::swim::ids::BANJO_DIVE;
use super::kazooie::swim::{KazooieSwimBounds, KazooieSwimServices};
use super::kazooie::{KazooieServices, hook_of, pressed, scratch_word, set_scratch_word, wants};
use super::swim_underwater::ids::{DIVE_PLUNGE, OUT_OF_WATER};
use crate::actors::player::input::Intent;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::{DroneRequest, state_has};
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, StateTraits, TurnMode, YawUpdateMode,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{lerp, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The states this unit names (the numbers are the original's).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// 0x2E: paddling on the surface.
    pub const SWIM_PADDLE: PlayerStateId = PlayerStateId(0x2E);
    /// 0x77: resting in the water.
    pub const SWIM_REST: PlayerStateId = PlayerStateId(0x77);
    /// 0x96: the drone in the water.
    pub const SWIM_DRONE: PlayerStateId = PlayerStateId(0x96);
    /// 0x30: the dive of the pair (not split up).
    pub const SURFACE_DIVE: PlayerStateId = PlayerStateId(0x30);
    /// 0x0D: the state the time-up flags hand over to.
    pub const TIME_UP: PlayerStateId = PlayerStateId(0x0D);
}

use ids::{SURFACE_DIVE, SWIM_PADDLE, TIME_UP};

/// The flags that hand over to [`TIME_UP`] (the numbers are the original's).
const TIME_UP_PENDING: PlayerFlagId = PlayerFlagId(0x06);
const TIME_UP_AGAIN_PENDING: PlayerFlagId = PlayerFlagId(0x14);

/// The animations of the states (the numbers are the original's asset indices).
const TREAD_ANIMATION: i16 = 0x57;
const PADDLE_ANIMATION: i16 = 0x39;

/// The sounds (the numbers are the original's).
const SURFACING_SOUND: i32 = 0x461;
const TREAD_SOUND: i32 = 0x46F;
const PADDLE_SOUND: i32 = 0x40C;

/// The water's gravity and terminal velocity.
const WATER_GRAVITY: f32 = 100.0;
const WATER_TERMINAL_VELOCITY: f32 = 133.33;

/// The model point the breath bubble comes from, by the draw (1 is the mouth, 2 the beak).
const MOUTH: i32 = 1;
const BEAK: i32 = 2;

/// The ten animations the treading cycles through (`D_80800B90_bsswim`): ROM content, loaded from
/// the overlay's data by the world; no value of it is written in the code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreadAnimations(pub [i16; 10]);

/// Where the world keeps the unit's ROM table (the plan's `StateTablesWorld` of group S1 owns it
/// once it is ported, and this trait's one method moves there).
pub trait SwimTablesWorld {
    /// The table of the treading's animations.
    fn tread_animations(&self) -> TreadAnimations;
}

/// What the unit asks of other owners' code beyond [`KazooieServices`] and
/// `KazooieSwimServices`, one method per original callee (the oracle stubs each at its address;
/// plan `s3/swim` §9). A new narrow trait (note 12): the concrete world forwards each method to
/// its owner's function.
pub trait SwimSurfaceServices {
    /// `func_8008E23C`. Whether Banjo and Kazooie are split up.
    fn surface_pair_apart(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E0E8`. Whether the pair is split and nothing rides in the backpack.
    fn surface_apart_and_backpack_free(&mut self, player: PlayerSlot) -> bool;
    /// `_bapackctrl_entrypoint_5`. How the backpack hangs (3 normal, 4 in the water).
    fn surface_set_backpack_pose(&mut self, player: PlayerSlot, pose: u32);
    /// `func_800CF67C`. The air left as a fraction of the full air.
    fn surface_air_fraction(&mut self) -> f32;
    /// `func_8008D214`. Whether the player may dive.
    fn surface_can_dive(&mut self, player: PlayerSlot) -> bool;
    /// `bainput_should_dive`. Whether the intent asks for the dive.
    fn wants_dive(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009650C`. Whether the sweep hit something (the count is not zero).
    fn surface_has_contact(&mut self, player: PlayerSlot) -> bool;
    /// `func_80096440`. The normal of the contact.
    fn surface_contact_normal(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800964DC`. The water surface's height.
    fn surface_water_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009C150`. The height of the player's position.
    fn surface_position_height(&mut self, player: PlayerSlot) -> f32;
    /// `bainput_setDiveCooldown`. The time until the next dive (the original's second argument,
    /// 4, is not used by the callee).
    fn surface_set_dive_cooldown(&mut self, player: PlayerSlot, seconds: f32);
}

/// What the breath bubble asks beyond the swim's own services: the one callee that is also the
/// water search of the surface states.
pub trait BreathWaterServices {
    /// `func_80096544`. Whether water was found at the player.
    fn surface_water_found(&mut self, player: PlayerSlot) -> bool;
}

/// The bound of the breath bubble ([`spawn_breath_bubble`]): exactly what it calls. Mumbo's swim
/// states ask for it too, the bubble being the code of their `func_80800000_bsmumswim`.
pub trait BreathBubbleBounds: KazooieSwimServices + BreathWaterServices {}

impl<W> BreathBubbleBounds for W where W: KazooieSwimServices + BreathWaterServices {}

/// The bound of the four states.
pub trait SwimBounds:
    KazooieSwimBounds + SwimSurfaceServices + SwimTablesWorld + BreathBubbleBounds
{
}

impl<W> SwimBounds for W where
    W: KazooieSwimBounds + SwimSurfaceServices + SwimTablesWorld + BreathBubbleBounds
{
}

/// The dive the surface leads to (`func_80800000_bsswim`): Banjo's when the pair is split up, else
/// the pair's.
#[doc(alias = "func_80800000_bsswim")]
#[must_use]
pub fn dive_state<W: SwimBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    if world.surface_pair_apart(player) {
        BANJO_DIVE
    } else {
        SURFACE_DIVE
    }
}

/// A breath bubble at the mouth or the beak when water was found (`func_80800030_bsswim`, and
/// Mumbo's `func_80800000_bsmumswim`: the same code): the point is drawn (a draw above one half is
/// the mouth, else the beak), the emitter's particles start moving downwards in a box, one
/// particle.
#[doc(alias = "func_80800030_bsswim")]
#[doc(alias = "func_80800000_bsmumswim")]
pub fn spawn_breath_bubble<W: BreathBubbleBounds>(world: &mut W, player: PlayerSlot) {
    if !world.surface_water_found(player) {
        return;
    }
    let point = if world.swim_rng_mut().next_unit() > 0.5 {
        MOUTH
    } else {
        BEAK
    };
    let at = world.model_point(player, point);
    let emitter = world.spawn_player_air_bubbles(player, &at, 0.0);
    world.set_emitter_velocity_box(emitter, [-60, -100, -60], [60, 0, 60]);
    world.start_emitter(emitter, 1);
}

/// The treading's next animation (`func_808000E0_bsswim`): the table's animation at the cycle's
/// position starts where the running one is when it is another one; the position goes on and wraps
/// at ten.
#[doc(alias = "func_808000E0_bsswim")]
pub fn step_tread_animation<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    let table = world.tread_animations();
    let position = scratch_word(world, player, 0);
    let wanted = table.0[position as usize];
    let controller = world.player_mut(player).animation.controller_mut();
    if controller.animation_id() != i32::from(wanted) {
        let timer = controller.animation_timer();
        controller.set_start(timer);
        controller.set_animation_index(wanted);
        controller.start();
    }
    let next = position + 1;
    set_scratch_word(world, player, 0, if next >= 10 { 0 } else { next });
}

/// The paddle's speed (`func_80800178_bsswim`): the target speed is zero in the stick's centre
/// zone, else the stick's position in the zone mapped between 30 and 300.
#[doc(alias = "func_80800178_bsswim")]
pub fn set_paddle_speed<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    let stick = &world.player(player).stick;
    let position = stick.zone_position();
    let centred = stick.zone() == StickZone::Dead;
    let physics = &mut world.player_mut(player).physics;
    if centred {
        physics.set_target_speed(0.0);
        return;
    }
    physics.set_target_speed(lerp(position, 30.0, 300.0));
}

/// The water's enter (`func_808001DC_bsswim`): unless the state before was one of the water's,
/// gravity, terminal velocity, the stick's zones and the collision mode are set for the surface and
/// the backpack takes its pose in the water when the pair is split with it free.
#[doc(alias = "func_808001DC_bsswim")]
pub fn enter_water<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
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
    if world.surface_apart_and_backpack_free(player) {
        world.surface_set_backpack_pose(player, 4);
    }
}

/// The water's exit (`func_80800270_bsswim`): unless the next state is one of the water's, terminal
/// velocity, gravity, the stick's zones and the collision mode are put back and the backpack takes
/// its normal pose when the pair is split with it free.
#[doc(alias = "func_80800270_bsswim")]
pub fn leave_water<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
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
    world.player_mut(player).stick.reset_zones();
    world.set_collision_mode(player, 1);
    if world.surface_apart_and_backpack_free(player) {
        world.surface_set_backpack_pose(player, 3);
    }
}

// ------------------------------------------------------------------------------- treading

/// The treading's enter (`func_808002E0_bsswim`): the water; coming from under the water the
/// surfacing sound (at full volume after drowning, else by the air left, none after the plunge)
/// and the dive's cooldown; the treading animation, kept (only its duration set) when it runs and
/// the state before was not the plunge; the modes, the bounded yaw, no speed, the cycle's start
/// and the camera.
#[doc(alias = "func_808002E0_bsswim")]
pub fn tread_enter<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    let previous = world.player(player).state.previous();
    let blend = if previous == DIVE_PLUNGE { 0.8 } else { 0.5 };
    let table = &world.players().state_table;
    if state_has(table, previous, StateTraits::UNDERWATER) {
        if previous == PlayerStateId::DROWN {
            world.play_voice_with_volume(player, SURFACING_SOUND, 1.0, 30000);
        } else if previous != DIVE_PLUNGE {
            let air = world.surface_air_fraction();
            let volume = truncate_to_i32(remap_clamped(air, 1.0, 0.0, 8000.0, 30000.0));
            world.play_voice_with_volume(player, SURFACING_SOUND, 1.0, volume);
        }
        world.surface_set_dive_cooldown(player, 0.7);
    }
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    if controller.animation_id() == i32::from(TREAD_ANIMATION) && previous != DIVE_PLUNGE {
        controller.set_duration(1.2);
    } else {
        controller.reset(&settings);
        controller.set_transition_duration(blend);
        controller.set_animation_index(TREAD_ANIMATION);
        controller.set_playback_type(PlaybackType::Loop);
        controller.set_start(0.3);
        controller.set_duration(1.2);
        controller.start();
    }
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
    set_scratch_word(world, player, 0, 0);
    world.force_camera(player, 8);
}

/// The treading's update (`func_808004C4_bsswim`), in order: a ripple and a breath bubble on one
/// frame in eight each (each with its own draw), the voice and the animation's step at their
/// points; then the paddle when the stick leaves the centre, the land's idle out of the water, the
/// drone's look in the first person, the dive, the jump on A while clamped, the time-up state (the
/// last that holds wins).
#[doc(alias = "func_808004C4_bsswim")]
pub fn tread_update<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.swim_masked_frames(7) == 0 && world.swim_rng_mut().next_unit() < 0.5 {
        world.spawn_player_ripple(player, 1);
    }
    if world.swim_masked_frames(7) == 0 && world.swim_rng_mut().next_unit() < 0.5 {
        spawn_breath_bubble(world, player);
    }
    if world.player(player).animation.is_at(0.01) {
        world.play_voice_random(player, TREAD_SOUND, 0.85, 1.15, 0x3E80, 0x3E80);
    }
    if world.player(player).animation.is_at(0.4348) {
        step_tread_animation(world, player);
    }
    if world.player(player).stick.zone() == StickZone::First {
        next = SWIM_PADDLE;
    }
    if !KazooieServices::in_water(world, player) {
        next = OUT_OF_WATER;
    }
    if wants(world, player, Intent::EnterFirstPerson) {
        next = world.drone_state(player, DroneRequest::Look);
    }
    if world.wants_dive(player) {
        next = dive_state(world, player);
    }
    if world.is_clamped(player) && pressed(world, player, ControllerButton::A) {
        next = PlayerStateId::JUMP;
    }
    if time_up(world, player) {
        next = TIME_UP;
    }
    KazooieServices::set_state(world, player, next);
}

/// Whether one of the time-up flags is set.
fn time_up<W: SwimBounds>(world: &W, player: PlayerSlot) -> bool {
    let flags = &world.player(player).flags;
    !flags.is_clear(TIME_UP_PENDING) || !flags.is_clear(TIME_UP_AGAIN_PENDING)
}

/// The treading's exit (`func_80800688_bsswim`): the water's exit, then the camera back.
#[doc(alias = "func_80800688_bsswim")]
pub fn tread_exit<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    leave_water(world, player);
    world.clear_forced_camera(player);
}

// ------------------------------------------------------------------------------- paddling

/// The paddle's enter (`func_808006C4_bsswim`): the water, the paddle's animation unless it runs,
/// the update mode, the duration and speed ranges, the bounded yaw, the turn and the physics.
#[doc(alias = "func_808006C4_bsswim")]
pub fn paddle_enter<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    let previous = world.player(player).state.previous();
    let blend = if previous == DIVE_PLUNGE { 0.8 } else { 0.4 };
    let settings = world.animation_settings();
    let block = world.player_mut(player);
    let controller = block.animation.controller_mut();
    if controller.animation_id() != i32::from(PADDLE_ANIMATION) {
        controller.reset(&settings);
        controller.set_animation_index(PADDLE_ANIMATION);
        controller.set_transition_duration(blend);
        controller.set_start(0.8);
        controller.set_playback_type(PlaybackType::Loop);
        controller.start();
    }
    block.animation.set_update_mode(PlayerAnimUpdateMode(2));
    block.animation.set_duration_range(0.3, 1.5);
    block.animation.set_speed_range(30.0, 300.0, 1.2, 0.7);
    block.yaw.set_update_mode(YawUpdateMode(3));
    block.yaw.set_bounded_speed(500.0, 5.0);
    block.turn_control.set_mode(TurnMode(1));
    world.swim_set_physics_mode(player, PlayerPhysicsMode(2));
}

/// The paddle's update (`func_808007F8_bsswim`), in order: the splashes and the strokes' sounds at
/// their points, the speed; then the treading when the stick is centred, the land's idle out of the
/// water, the dive (by a contact below a wall's slope with the water far above the player, or by
/// the intent), the jump on A while clamped, the time-up state (the last that holds wins).
#[doc(alias = "func_808007F8_bsswim")]
pub fn paddle_update<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.38) {
        world.spawn_player_splash(player, 1);
    }
    if world.player(player).animation.is_at(0.88) {
        world.spawn_player_splash(player, 0);
    }
    if world.player(player).animation.is_at(0.2) {
        world.play_voice_random_pitch(player, PADDLE_SOUND, 0.9, 1.1);
    }
    if world.player(player).animation.is_at(0.7) {
        world.play_voice_random_pitch(player, PADDLE_SOUND, 0.9, 1.1);
    }
    set_paddle_speed(world, player);
    if world.player(player).stick.zone() == StickZone::Dead {
        next = PlayerStateId::SWIM;
    }
    if !KazooieServices::in_water(world, player) {
        next = OUT_OF_WATER;
    }
    if world.surface_has_contact(player) && world.surface_can_dive(player) {
        let normal = world.surface_contact_normal(player);
        if normal.y < -0.7 {
            let surface = world.surface_water_height(player);
            if surface - world.surface_position_height(player) > 90.0 {
                next = dive_state(world, player);
            }
        }
    }
    if world.wants_dive(player) {
        next = dive_state(world, player);
    }
    if world.is_clamped(player) && pressed(world, player, ControllerButton::A) {
        next = PlayerStateId::JUMP;
    }
    if time_up(world, player) {
        next = TIME_UP;
    }
    KazooieServices::set_state(world, player, next);
}

/// The paddle's exit (`func_808009F0_bsswim`): the water's exit.
#[doc(alias = "func_808009F0_bsswim")]
pub fn paddle_exit<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    leave_water(world, player);
}

// ----------------------------------------------------------------------------------- rest

/// The rest's exit (`func_80800A24_bsswim`): the rest's end, then the water's exit.
#[doc(alias = "func_80800A24_bsswim")]
pub fn swim_rest_exit<W: SwimBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_water(world, player);
}

/// The rest's enter (`func_80800A4C_bsswim`): the water, then the rest's start.
#[doc(alias = "func_80800A4C_bsswim")]
pub fn swim_rest_enter<W: SwimBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_80800A74_bsswim`): the state the rest hands on to when it is over.
#[doc(alias = "func_80800A74_bsswim")]
pub fn swim_rest_update<W: SwimBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    KazooieServices::set_state(world, player, next);
}

// ---------------------------------------------------------------------------------- drone

/// The drone's enter (`func_80800AC8_bsswim`): the water, then the drone's enter.
#[doc(alias = "func_80800AC8_bsswim")]
pub fn swim_drone_enter<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    enter_water(world, player);
    KazooieServices::drone_enter(world, player);
}

/// The drone's update (`func_80800AF0_bsswim`): the land's idle when the look reaches land; the
/// drone's frame runs either way.
#[doc(alias = "func_80800AF0_bsswim")]
pub fn swim_drone_update<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.looks_on_land(player) {
        next = OUT_OF_WATER;
    }
    KazooieServices::drone_update(world, player);
    KazooieServices::set_state(world, player, next);
}

/// The drone's exit (`func_80800B34_bsswim`): the drone's exit, then the water's.
#[doc(alias = "func_80800B34_bsswim")]
pub fn swim_drone_exit<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_exit(world, player);
    leave_water(world, player);
}

// -------------------------------------------------------------------------------- interrupts

/// The default answer of the family (the table entry `func_80099B94`, ported by 4c).
pub fn answer_interrupt_hook<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt(world, player);
}

/// The drone's interrupt (the table entry `_bsdrone_entrypoint_3`, s1/drone's).
pub fn swim_drone_interrupt<W: SwimBounds>(world: &mut W, player: PlayerSlot) {
    KazooieServices::drone_interrupt(world, player);
}

// ----------------------------------------------------------------------------- the getters

/// The treading's row of the state table (`D_80800BA4_bsswim`, `bsswim_entrypoint_0`).
#[doc(alias = "bsswim_entrypoint_0")]
#[doc(alias = "_bsswim_entrypoint_0")]
#[must_use]
pub fn tread_hook<W: SwimBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        tread_exit::<W>,
        tread_enter::<W>,
        tread_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The paddle's row of the state table (`D_80800BB4_bsswim`, `bsswim_entrypoint_1`).
#[doc(alias = "bsswim_entrypoint_1")]
#[doc(alias = "_bsswim_entrypoint_1")]
#[must_use]
pub fn paddle_hook<W: SwimBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        paddle_exit::<W>,
        paddle_enter::<W>,
        paddle_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The rest's row of the state table (`D_80800BC4_bsswim`, `bsswim_entrypoint_2`).
#[doc(alias = "bsswim_entrypoint_2")]
#[doc(alias = "_bsswim_entrypoint_2")]
#[must_use]
pub fn swim_rest_hook<W: SwimBounds + RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        swim_rest_exit::<W>,
        swim_rest_enter::<W>,
        swim_rest_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The drone's row of the state table (`D_80800BD4_bsswim`, `bsswim_entrypoint_3`).
#[doc(alias = "bsswim_entrypoint_3")]
#[doc(alias = "_bsswim_entrypoint_3")]
#[must_use]
pub fn swim_drone_hook<W: SwimBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        swim_drone_exit::<W>,
        swim_drone_enter::<W>,
        swim_drone_update::<W>,
        swim_drone_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod world;
