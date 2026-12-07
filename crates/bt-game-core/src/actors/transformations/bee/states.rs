//! `actors::transformations::bee::states` (TU `bs/bee.c`, overlay `bsbee`): what the bee's
//! fourteen states share: the state names, the family's bounds and services, the session (the
//! sting, the pitch's and roll's rates, the collision size, the stick's zones, the hit spheres,
//! the egg option and the shadow), the thin interrupt hooks and the stick's speed on the ground.
//! The states themselves are the two inline modules [`fly`] (`bs/beefly.c`, the air) and
//! [`ground`] (`bs/beemain.c`, the ground).
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1 case 2): hooks are `<state>_<script>`
//! functions over the family's bounds ([`BeeBounds`]), the state table's getters are
//! `<state>_hook` (a `match` over the script, `row`), and each update ends in at most one
//! `set_state`.
//!
//! Equivalence decisions:
//! - A call without arguments (`_bsbee_entrypoint_2()`, `func_80090A2C()`, …) passes the player
//!   still in `$a0` (G5); the player is passed explicitly. The update of the session
//!   (`bsbee_entrypoint_2`, K&R, declared `int` without a result) is [`update_bee_session`].
//! - A float the C passes as its bit pattern through an unprototyped call (`0x447A0000`) is the
//!   float it stands for.
//! - The session is [`enter_bee_session`] / [`leave_bee_session`]; the family's class is
//!   [`BEE_CLASS`] (`func_8009E74C` / `func_8009E77C`), the name the plan gives to
//!   [`StateClass::BEE`], which main already has.
//! - The ROM tables of the air states (the boost's animation durations and pitch bonuses, the
//!   two particle scripts) are not written into the port: the durations and the bonuses are the
//!   services [`BeeServices::boost_animation_duration`] and [`BeeServices::boost_pitch_bonus`]
//!   (the table's entry of a boost level), the scripts are the references [`WING_PUFF`] and
//!   [`DIVE_TRAIL`].
//! - The fourteen state-table getters of the three TUs are the `<state>_hook` functions of the two
//!   modules; their interrupt words are the family's answers ([`answer_hook`] for
//!   `func_80099B94`, the detonator's [`answer_interrupt_later_hook`](crate::actors::transformations::detonator::states::answer_interrupt_later_hook) for `func_80099AA8`) and the
//!   bee's own ([`fly::fly_interrupt`], [`ground::die_interrupt`], the detonator's death and drone
//!   answers).
//! - The services the states call on other owners' code are the narrow trait [`BeeServices`]
//!   beside the detonator's bundle ([`DetonatorBounds`]), the flight's ([`FlightWorld`]) and the
//!   sting's and the buzz's ([`StingServices`], [`BuzzServices`]): the existing traits of those
//!   owners are far wider than the calls made here. A method both the detonator's and the
//!   flight's trait have (`set_state`, `set_modes`) is called through the detonator's.

pub mod fly;
pub mod ground;

#[cfg(test)]
mod hook_tests;

use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::movement::flight::FlightWorld;
use crate::actors::player::{
    DroneMode, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    StateClass, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::bee::{BuzzServices, StingServices, end_sting};
use crate::actors::transformations::detonator::states::{DetonatorBounds, DetonatorStates};
use crate::world::manager::MapOptions;
use bt_input::mapping::ControllerButton;

// ===================================================================== names

impl PlayerStateId {
    /// The bee's rest (`bsbeemain_entrypoint_10`).
    pub const BEE_REST: Self = Self(0x6B);
    /// The bee's idle on the ground (`bsbeemain_entrypoint_0`).
    pub const BEE_IDLE: Self = Self(0x85);
    /// The bee's walk (`bsbeemain_entrypoint_1`).
    pub const BEE_WALK: Self = Self(0x86);
    /// The bee's jump (`bsbeemain_entrypoint_2`).
    pub const BEE_JUMP: Self = Self(0x87);
    /// The bee's fall (`bsbeemain_entrypoint_3`).
    pub const BEE_FALL: Self = Self(0x88);
    /// The bee's weak knock-back (`bsbeemain_entrypoint_7`).
    pub const BEE_OW: Self = Self(0x89);
    /// The bee's death (`bsbeemain_entrypoint_9`).
    pub const BEE_DIE: Self = Self(0x8A);
    /// The bee's take-off (`bsbeefly_entrypoint_0`).
    pub const BEE_TAKE_OFF: Self = Self(0x8B);
    /// The bee's flight (`bsbeefly_entrypoint_1`).
    pub const BEE_FLY: Self = Self(0x8C);
    /// The bee's rest in the air (`bsbeefly_entrypoint_2`).
    pub const BEE_FLY_REST: Self = Self(0x8D);
    /// The bee's drone (`bsbeemain_entrypoint_11`).
    pub const BEE_DRONE: Self = Self(0x9D);
    /// The bee's strong knock-back (`bsbeemain_entrypoint_8`).
    pub const BEE_BUMP: Self = Self(0xA3);
    /// The bee's knock-back in the air (`bsbeefly_entrypoint_3`).
    pub const BEE_FLY_OW: Self = Self(0xC0);
    /// The bee's crash in the air (`bsbeefly_entrypoint_4`).
    pub const BEE_FLY_BONK: Self = Self(0x18C);
}

impl crate::actors::player::InterruptId {
    /// The boost's request (`func_808005B0_bsbeefly`'s `0x18`).
    pub const BOOST: Self = Self(0x18);
    /// The revival of a dead player (`func_80800FF0_bsbeemain`'s `0x83`).
    pub const REVIVE: Self = Self(0x83);
}

// ================================================================== the constants

/// The family's state class (the bee's session takes and gives it back).
pub const BEE_CLASS: StateClass = StateClass::BEE;
/// The particle script of the wing puffs (`D_80800DC0_bsbeefly`): ROM content, a reference.
pub const WING_PUFF: ParticleScriptRef = ParticleScriptRef(1);
/// The particle script of the dive's trail (`D_80800DE8_bsbeefly`): ROM content, a reference.
pub const DIVE_TRAIL: ParticleScriptRef = ParticleScriptRef(2);

/// The flags the session sets: the bee's two (`baflag_set(player, 3)` and `4`).
const FLAG_THREE: PlayerFlagId = PlayerFlagId(3);
const FLAG_FOUR: PlayerFlagId = PlayerFlagId(4);

/// The pitch's and the roll's rates (rate, acceleration) of the session.
const TURN_RATES: (f32, f32) = (1000.0, 12.0);
/// The collision size the session starts with (the sweep, `func_800959C8`), then the final one.
const FIRST_SIZE: (f32, f32) = (50.0, 25.0);
const SESSION_SIZE: (f32, f32) = (75.0, 43.0);
/// How high the tracker looks for a step in the session.
const PROBE_TOP: f32 = 75.0;
/// The stick's zones: the first one's upper end, and the second one's.
const ZONE_MAXIMA: (f32, f32) = (0.03, 1.0);
/// The hit spheres' radii of the session.
const SPHERE_RADII: (f32, f32) = (30.0, 40.0);
/// The model's shadow while the session holds (the session's end puts 1.0 back).
const SESSION_SHADOW: f32 = 1.099_990_8;

// ================================================================== the services

/// What the bee's states ask of other owners' code, beyond the detonator's bundle, the flight's
/// and the sting's and buzz's traits: one method per original function.
pub trait BeeServices {
    /// `func_8009DE38`. A voice of the player (sound, pitch).
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DF18`. A voice with a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_800A2CE8`. A footstep at an animation frame (frame, kind).
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `func_800A02DC`. The state the player's flags ask for instead of `state`.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_8009D820`. One of two cries on the voice, by a draw (pitch).
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_800A0180`. The music of a death.
    fn play_death_music(&mut self, player: PlayerSlot);
    /// `func_800EA068`. Whether the map has one of the options.
    fn map_has(&mut self, options: MapOptions) -> bool;
    /// `_basudie_entrypoint_1`. The death is announced (the dying player's own start).
    fn announce_death(&mut self, player: PlayerSlot);
    /// `_ncbadie_entrypoint_3(func_800A4CA8(player), distance)`. The death's camera.
    fn start_death_camera(&mut self, player: PlayerSlot, distance: f32);
    /// `_basudie_entrypoint_0`. The death's end.
    fn finish_death(&mut self, player: PlayerSlot);
    /// `func_80101180`. Sends a message with an argument to every actor with an actor id.
    fn send_to_actor_id(&mut self, actor_id: i32, message: i32, argument: i32);
    /// `_bafpctrl_entrypoint_18`. Starts or ends the first person's ride of the flight.
    fn set_first_person_ride(&mut self, player: PlayerSlot, on: bool);
    /// `bakey_held`. Whether the player holds the button.
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `_badrone_entrypoint_3`. The drone's mode.
    fn drone_mode(&mut self, player: PlayerSlot) -> DroneMode;
    /// `_bafpctrl_entrypoint_10`. Holds the eggs back (or lets them go) in the first person.
    fn set_first_person_eggs_blocked(&mut self, player: PlayerSlot, blocked: u8);
    /// The boost's flap duration of a boost level (`D_80800E28_bsbeefly[level]`, ROM content).
    fn boost_animation_duration(&mut self, level: i32) -> f32;
    /// The boost's pitch bonus of a boost level (`D_80800E3C_bsbeefly[level]`, ROM content).
    fn boost_pitch_bonus(&mut self, level: i32) -> f32;
}

/// What the states of the bee's family ask of the world (`BeeBounds`, T3).
pub trait BeeBounds:
    DetonatorBounds + FlightWorld + StingServices + BuzzServices + MovementDataAccess + BeeServices
{
}

impl<W> BeeBounds for W where
    W: DetonatorBounds
        + FlightWorld
        + StingServices
        + BuzzServices
        + MovementDataAccess
        + BeeServices
{
}

// ================================================================== the table's rows

/// The state table's four hooks of a state, as the getters hand them out.
pub(super) fn row<W>(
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

/// The frame's time step (`func_800D8FF8`): the buzz's trait's method (the animation's trait has
/// the same, and a call by name would be ambiguous).
pub(super) fn frame_delta<W: BeeBounds>(world: &mut W) -> f32 {
    BuzzServices::frame_delta(world)
}

/// Changes the state (`bs_setState`): the detonator's trait's method (the flight's trait has the
/// same, and a call by name would be ambiguous).
pub(super) fn set_state<W: BeeBounds>(world: &mut W, player: PlayerSlot, state: PlayerStateId) {
    DetonatorStates::set_state(world, player, state);
}

/// Sets the four modes at once (`func_8009FFD8`): as [`set_state`], the detonator's method.
pub(super) fn set_modes<W: BeeBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: PlayerAnimUpdateMode,
    yaw: YawUpdateMode,
    turn: TurnMode,
    physics: PlayerPhysicsMode,
) {
    DetonatorStates::set_modes(world, player, animation, yaw, turn, physics);
}

/// A hook of a state that hands the interrupt to the default answer (`func_80099B94`): a thin
/// hook of the family (G6).
pub fn answer_hook<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::answer_interrupt(world, player);
}

// ================================================================== the session

/// Leaves the family (`bsbee_entrypoint_0`; every exit hook of the family): unless the next state
/// is of the bee's class, the egg option, the pitch, the roll, the stick's zones, the face, the
/// flags, the hit spheres, the collision size and the shadow are put back and the sting ends.
#[doc(alias = "bsbee_entrypoint_0")]
#[doc(alias = "_bsbee_entrypoint_0")]
pub fn leave_bee_session<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .next_is(&world.players().state_table, BEE_CLASS)
    {
        return;
    }
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.stick.pop_zones();
    block.appearance.set_expression(0);
    block.appearance.set_leg_pose(0);
    block.flags.clear(FLAG_THREE);
    block.flags.clear(FLAG_FOUR);
    block.hit_spheres.restore();
    block.collision.reset_size();
    end_sting(world, player);
    world.player_mut(player).model.set_shadow_scale(1.0);
}

/// Enters the family (`bsbee_entrypoint_1`; every enter hook of the family): unless the previous
/// state is of the bee's class, the sting is reset, the pitch's and the roll's rates, the
/// collision size, the flags, the stick's zones, the hit spheres, the egg option and the shadow
/// are set.
#[doc(alias = "bsbee_entrypoint_1")]
#[doc(alias = "_bsbee_entrypoint_1")]
pub fn enter_bee_session<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .previous_is(&world.players().state_table, BEE_CLASS)
    {
        return;
    }
    let block = world.player_mut(player);
    block.bee.reset_sting();
    block.pitch.set_rate(TURN_RATES.0, TURN_RATES.1);
    block.roll.set_rate(TURN_RATES.0, TURN_RATES.1);
    block.collision.set_size(FIRST_SIZE.0, FIRST_SIZE.1);
    block.flags.set(FLAG_THREE);
    block.flags.set(FLAG_FOUR);
    block.stick.push_zones();
    block.stick.set_zone_max(0, ZONE_MAXIMA.0);
    block.stick.set_zone_max(1, ZONE_MAXIMA.1);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, SPHERE_RADII.0);
    block.hit_spheres.set_radius(1, SPHERE_RADII.1);
    block.collision.set_size(SESSION_SIZE.0, SESSION_SIZE.1);
    block.collision.set_probe_top(PROBE_TOP);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    block.model.set_shadow_scale(SESSION_SHADOW);
}

/// The session's update (`bsbee_entrypoint_2`, K&R, declared `int` without a result; every update
/// hook of the family): the bee's sting counts its cooldown down by the frame's time step.
#[doc(alias = "bsbee_entrypoint_2")]
#[doc(alias = "_bsbee_entrypoint_2")]
pub fn update_bee_session<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let frame_time = frame_delta(world);
    world.player_mut(player).bee.update(frame_time);
}
